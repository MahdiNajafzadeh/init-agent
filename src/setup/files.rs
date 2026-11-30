use anyhow::{Context, Result};
use crate::config::Config;
use crate::config::File;
use crate::config::Permission;
use inquire::{Text, Confirm};

pub fn prompt(config: &mut Config) -> Result<()> {
    loop {
        if config.files.is_empty() {
            println!("No files configured.");
        } else {
            println!("Files:");
            for (path, file) in &config.files {
                println!("  - {}: {} (Read: {}, Write: {})", path, file.description, file.permission.read, file.permission.write);
            }
        }

        if !Confirm::new("Add a file?").with_help_message("Enter the path, description, and permissions").prompt().unwrap_or(false) {
            if !config.files.is_empty() {
                if !Confirm::new("Remove a file?").with_help_message("Enter the path of the file to remove").prompt().unwrap_or(false) {
                    break;
                }
                let path = Text::new("File Path").prompt().context("Failed to prompt for file path")?;
                if config.files.remove(&path).is_some() {
                    println!("Removed {}.", path);
                } else {
                    println!("File {} not found.", path);
                }
            } else {
                break;
            }
        } else {
            let path = Text::new("File Path").prompt().context("Failed to prompt for file path")?;
            let description = Text::new("Description").prompt().context("Failed to prompt for description")?;
            let read = Text::new("Read Permission (e.g., 'r')").prompt().context("Failed to prompt for read permission")?;
            let write = Text::new("Write Permission (e.g., 'w')").prompt().context("Failed to prompt for write permission")?;
            
            config.files.insert(path, File {
                description,
                permission: Permission {
                    read,
                    write,
                },
            });
        }
    }
    Ok(())
}
