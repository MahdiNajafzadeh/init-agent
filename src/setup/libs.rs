use anyhow::{Context, Result};
use crate::config::Config;
use inquire::{Text, Confirm};

pub fn prompt(config: &mut Config) -> Result<()> {
    loop {
        if config.libs.is_empty() {
            println!("No libraries configured.");
        } else {
            println!("Libraries:");
            for (lib, desc) in &config.libs {
                println!("  - {}: {}", lib, desc);
            }
        }

        if !Confirm::new("Add a library?").with_help_message("Enter the name and description").prompt().unwrap_or(false) {
            if !config.libs.is_empty() {
                if !Confirm::new("Remove a library?").with_help_message("Enter the name of the library to remove").prompt().unwrap_or(false) {
                    break;
                }
                let name = Text::new("Library Name").prompt().context("Failed to prompt for library name")?;
                if config.libs.remove(&name).is_some() {
                    println!("Removed {}.", name);
                } else {
                    println!("Library {} not found.", name);
                }
            } else {
                break;
            }
        } else {
            let name = Text::new("Library Name").prompt().context("Failed to prompt for library name")?;
            let desc = Text::new("Library Description").prompt().context("Failed to prompt for library description")?;
            config.libs.insert(name, desc);
        }
    }
    Ok(())
}
