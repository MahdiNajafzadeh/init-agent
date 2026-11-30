use anyhow::{Context, Result};

use crate::config::Config;

pub mod project_description;
pub mod project_name;
pub mod stack;
pub mod tools;

pub fn autodetect(config: &mut Config) -> Result<()> {
    // Detect programming language
    if std::path::Path::new("package.json").exists() {
        config.programming_language = Some("javascript".to_string());
    } else if std::path::Path::new("composer.json").exists() {
        config.programming_language = Some("php".to_string());
    } else if std::path::Path::new("pyproject.toml").exists() || std::path::Path::new("requirements.txt").exists() {
        config.programming_language = Some("python".to_string());
    } else if std::path::Path::new("Cargo.toml").exists() {
        config.programming_language = Some("rust".to_string());
    }

    project_name::autodetect(config).context("failed to autodetect project_name")?;
    project_description::autodetect(config).context("failed to autodetect project_description")?;
    stack::autodetect(config).context("failed to autodetect stack")?;
    tools::autodetect(config).context("failed to autodetect tools")?;
    Ok(())
}
