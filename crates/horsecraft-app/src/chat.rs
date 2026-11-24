//! Shared fleet LLM chat backed by `craft-ai-ui` / `~/.craft/ai_config.json`.
//! An empty model is an error. This module never invents a reply.

use craft_ai_ui::craft_ai_core::CraftAiConfig;

pub fn active_summary() -> String {
    let cfg = CraftAiConfig::load();
    let model = if cfg.model.trim().is_empty() {
        "(none selected)"
    } else {
        cfg.model.trim()
    };
    format!("{} / {}", cfg.provider, model)
}

pub fn ask(prompt: &str) -> Result<String, String> {
    let cfg = CraftAiConfig::load();
    let msgs = vec![("user".to_string(), prompt.to_string())];
    let (reply, _ms) = craft_ai_ui::complete_live(
        &cfg,
        "You are a concise equestrian assistant helping with HorseCraft.",
        &msgs,
    )?;
    Ok(reply)
}
