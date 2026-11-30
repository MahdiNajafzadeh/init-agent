use anyhow::{Context, Result};
use crate::config::Config;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn autodetect(config: &mut Config) -> Result<()> {
    let composer_json_path = Path::new("composer.json");
    if composer_json_path.exists() {
        let content = fs::read_to_string(composer_json_path)?;
        let json: Value = serde_json::from_str(&content)?;
        
        if let Some(description) = json.get("description").and_then(|v| v.as_str()) {
            config.project_description = description.to_string();
        }
    }
    Ok(())
}
