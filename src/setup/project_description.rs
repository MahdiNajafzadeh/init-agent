use anyhow::{Context, Result};
use crate::config::Config;
use inquire::Text;

pub fn prompt(config: &mut Config) -> Result<()> {
    if config.project_description.is_empty() {
        config.project_description = Text::new("Project Description")
            .with_help_message("Enter a brief description of your project")
            .prompt()
            .context("Failed to prompt for project description")?;
    } else {
        println!("Project Description: {}", config.project_description);
    }
    Ok(())
}
