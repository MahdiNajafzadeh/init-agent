use anyhow::Result;
use crate::config::Config;
use std::path::Path;
use std::collections::HashMap;

pub fn autodetect(config: &mut Config) -> Result<()> {
    let mut tools = HashMap::new();

    if Path::new(".git").exists() {
        tools.insert("git".to_string(), "Version control system".to_string());
    }
    if Path::new("Cargo.toml").exists() {
        tools.insert("cargo".to_string(), "Rust package manager".to_string());
    }
    if Path::new("package.json").exists() {
        tools.insert("npm".to_string(), "Node.js package manager".to_string());
    }
    if Path::new("composer.json").exists() {
        tools.insert("composer".to_string(), "PHP package manager".to_string());
    }
    if Path::new("pyproject.toml").exists() || Path::new("requirements.txt").exists() {
        tools.insert("pip".to_string(), "Python package manager".to_string());
    }
    if Path::new("Dockerfile").exists() || Path::new("docker-compose.yml").exists() {
        tools.insert("docker".to_string(), "Containerization platform".to_string());
    }

    for (tool, desc) in tools {
        config.tools.insert(tool, desc);
    }

    Ok(())
}
