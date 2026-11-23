//! HorseCraft CLI and MCP 2026-07-28 stdio server.
//! Stdout is JSON. Diagnostics go to stderr.

#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use horsecraft_core::{dispatch, Command, HorseError};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(
    name = "horsecraft",
    version,
    about = "HorseCraft demo: breeds, hay, and one stable diary"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Demo stable as JSON.
    Demo,
    /// Eight breeds as JSON.
    Breeds,
    /// One breed by id.
    Breed { id: String },
    /// Hay grams per day from body weight in kilograms.
    Hay { weight_kg: u32 },
}

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        run_mcp();
        return ExitCode::SUCCESS;
    }
    let cli = Cli::parse();
    let command = match cli.command {
        Cmd::Demo => Command::Demo,
        Cmd::Breeds => Command::Breeds,
        Cmd::Breed { id } => Command::Breed { id },
        Cmd::Hay { weight_kg } => Command::Hay { weight_kg },
    };
    print_result(dispatch(&command))
}

fn print_result(result: Result<Value, HorseError>) -> ExitCode {
    match result {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}

fn run_mcp() {
    eprintln!("[horsecraft] MCP stdio");
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let raw = match line {
            Ok(text) => text,
            Err(_) => break,
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(err) => {
                let response = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {err}") }
                });
                let _ = writeln!(stdout, "{response}");
                let _ = stdout.flush();
                continue;
            }
        };
        if parsed.get("id").is_none() {
            continue;
        }
        let id = parsed.get("id").cloned().unwrap_or(Value::Null);
        let method = parsed
            .get("method")
            .and_then(|item| item.as_str())
            .unwrap_or("");
        let params = parsed.get("params").cloned().unwrap_or_else(|| json!({}));
        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2026-07-28",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "horsecraft", "version": VERSION }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tools() }
            }),
            "tools/call" => tool_call(id, &params),
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };
        let _ = writeln!(stdout, "{response}");
        let _ = stdout.flush();
    }
}

fn tools() -> Value {
    json!([
        { "name": "horse_demo", "description": "Demo stable: Mira, hay, diary, reminders.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "horse_breeds", "description": "Eight breeds.", "inputSchema": { "type": "object", "properties": {} } },
        {
            "name": "horse_breed",
            "description": "One breed by id.",
            "inputSchema": { "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }
        },
        {
            "name": "horse_hay",
            "description": "Hay grams per day from body weight in kilograms.",
            "inputSchema": { "type": "object", "properties": { "weight_kg": { "type": "integer" } }, "required": ["weight_kg"] }
        }
    ])
}

fn tool_call(id: Value, params: &Value) -> Value {
    let name = params
        .get("name")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let command = match name {
        "horse_demo" => Some(Command::Demo),
        "horse_breeds" => Some(Command::Breeds),
        "horse_breed" => Some(Command::Breed {
            id: args
                .get("id")
                .and_then(|item| item.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        "horse_hay" => args
            .get("weight_kg")
            .and_then(Value::as_u64)
            .and_then(|kg| u32::try_from(kg).ok())
            .map(|weight_kg| Command::Hay { weight_kg }),
        _ => None,
    };
    let (payload, is_error) = match command {
        Some(command) => match dispatch(&command) {
            Ok(value) => (value, false),
            Err(err) => (json!({ "error": err.to_string() }), true),
        },
        None => (json!({ "error": format!("Unknown tool: {name}") }), true),
    };
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string());
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": { "content": [{ "type": "text", "text": text }], "isError": is_error }
    })
}
