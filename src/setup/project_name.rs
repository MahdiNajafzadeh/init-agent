use crate::config::Config;
use anyhow::{Context, Result};
use inquire::Text;

pub fn prompt(config: &mut Config) -> Result<()> {
    config.project_name = Text::new("Project Name")
        .with_default(config.project_name.clone().as_str())
        .with_help_message("Enter the name of your project")
        .prompt()
        .context("Failed to prompt for project name")?;
    Ok(())
}
