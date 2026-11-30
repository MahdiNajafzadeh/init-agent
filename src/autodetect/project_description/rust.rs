use anyhow::{Context, Result};
use crate::config::Config;
use toml::Value;
use std::fs;
use std::path::Path;

pub fn autodetect(config: &mut Config) -> Result<()> {
    let cargo_toml_path = Path::new("Cargo.toml");
    if cargo_toml_path.exists() {
        let content = fs::read_to_string(cargo_toml_path)?;
        let toml_val: Value = toml::from_str(&content)?;
        
        if let Some(package) = toml_val.get("package") {
            if let Some(description) = package.get("description").and_then(|v| v.as_str()) {
                config.project_description = description.to_string();
            }
        }
    }
    Ok(())
}
