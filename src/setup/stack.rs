use crate::config::Config;
use anyhow::{Context, Result};
use inquire::{Text};

pub fn prompt(config: &mut Config) -> Result<()> {
    config.stack = Some(
        Text::new("Stack")
            .with_default(config.stack.clone().unwrap_or(String::from("")).as_str())
            .with_help_message("Enter the primary technology stack (e.g., 'Rust, Actix')")
            .prompt()
            .context("Failed to prompt for stack")?
            .to_lowercase(),
    );
    Ok(())
}
