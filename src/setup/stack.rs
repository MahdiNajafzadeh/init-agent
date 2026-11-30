use anyhow::{Context, Result};
use crate::config::Config;
use inquire::Text;

pub fn prompt(config: &mut Config) -> Result<()> {
    if let Some(stack) = &config.stack {
        println!("Stack: {}", stack);
    } else {
        config.stack = Some(Text::new("Stack")
            .with_help_message("Enter the primary technology stack (e.g., 'Rust, Actix')")
            .prompt()
            .context("Failed to prompt for stack")?);
    }
    Ok(())
}
