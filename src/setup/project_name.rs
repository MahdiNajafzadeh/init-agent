use anyhow::{Context, Result};
use crate::config::Config;
use inquire::Text;

pub fn prompt(config: &mut Config) -> Result<()> {
    if config.project_name.is_empty() {
        config.project_name = Text::new("Project Name")
            .with_help_message("Enter the name of your project")
            .prompt()
            .context("Failed to prompt for project name")?;
    } else {
        println!("Project Name: {}", config.project_name);
    }
    Ok(())
}
