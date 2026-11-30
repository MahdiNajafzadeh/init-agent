use anyhow::{Context, Result};
use crate::config::Config;
use inquire::{Text, Confirm};

pub fn prompt(config: &mut Config) -> Result<()> {
    loop {
        if config.tools.is_empty() {
            println!("No tools configured.");
        } else {
            println!("Tools:");
            for (tool, desc) in &config.tools {
                println!("  - {}: {}", tool, desc);
            }
        }

        if !Confirm::new("Add a tool?").with_help_message("Enter the name and description").prompt().unwrap_or(false) {
            if !config.tools.is_empty() {
                if !Confirm::new("Remove a tool?").with_help_message("Enter the name of the tool to remove").prompt().unwrap_or(false) {
                    break;
                }
                let name = Text::new("Tool Name").prompt().context("Failed to prompt for tool name")?;
                if config.tools.remove(&name).is_some() {
                    println!("Removed {}.", name);
                } else {
                    println!("Tool {} not found.", name);
                }
            } else {
                break;
            }
        } else {
            let name = Text::new("Tool Name").prompt().context("Failed to prompt for tool name")?;
            let desc = Text::new("Tool Description").prompt().context("Failed to prompt for tool description")?;
            config.tools.insert(name, desc);
        }
    }
    Ok(())
}
