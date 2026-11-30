use anyhow::{Context, Result};
use crate::config::Config;
use toml::Value;
use std::fs;
use std::path::Path;

pub fn autodetect(config: &mut Config) -> Result<()> {
    let pyproject_toml_path = Path::new("pyproject.toml");
    if pyproject_toml_path.exists() {
        let content = fs::read_to_string(pyproject_toml_path)?;
        let toml_val: Value = toml::from_str(&content)?;
        
        if let Some(project) = toml_val.get("project") {
            if let Some(name) = project.get("name").and_then(|v| v.as_str()) {
                config.project_name = name.to_string();
            }
        }
    }
    Ok(())
}
