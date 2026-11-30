use crate::config::Config;
use anyhow::{Context, Result};
use inquire::Text;

pub fn prompt(config: &mut Config) -> Result<()> {
    config.project_description = Text::new("Project Description")
        .with_default(config.project_description.clone().as_str())
        .with_help_message("Enter a brief description of your project")
        .prompt()
        .context("Failed to prompt for project description")?;
    Ok(())
}
