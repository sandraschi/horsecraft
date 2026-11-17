//! Local model chat. An empty model is an error. This module never invents a reply.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub struct LlmConfig {
    pub model: String,
    pub host: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            model: String::new(),
            host: "127.0.0.1:11434".to_string(),
        }
    }
}

pub fn ask(config: &LlmConfig, prompt: &str) -> Result<String, String> {
    if config.model.trim().is_empty() {
        return Err("no model selected".to_string());
    }
    let body = serde_json::json!({
        "model": config.model,
        "stream": false,
        "messages": [{"role": "user", "content": prompt}]
    });
    let payload = serde_json::to_string(&body).map_err(|err| err.to_string())?;
    let addr = config
        .host
        .parse::<SocketAddr>()
        .map_err(|err| err.to_string())?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))
        .map_err(|err| format!("model endpoint refused: {err}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(45)))
        .map_err(|err| err.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|err| err.to_string())?;
    let header = format!(
        "POST /api/chat HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        config.host,
        payload.len()
    );
    stream
        .write_all(header.as_bytes())
        .map_err(|err| err.to_string())?;
    stream
        .write_all(payload.as_bytes())
        .map_err(|err| err.to_string())?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|err| err.to_string())?;
    let text = String::from_utf8_lossy(&raw).to_string();
    let json = match text.split_once("\r\n\r\n") {
        Some((_, rest)) => rest.trim(),
        None => text.trim(),
    };
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|err| format!("model reply was not JSON: {err}"))?;
    if let Some(err) = value.get("error").and_then(|item| item.as_str()) {
        return Err(err.to_string());
    }
    value
        .pointer("/message/content")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .ok_or_else(|| "empty model reply".to_string())
}
