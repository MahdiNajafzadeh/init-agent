use anyhow::Result;
use crate::config::Config;

pub mod project_name;
pub mod project_description;
pub mod stack;
pub mod tools;
pub mod files;
pub mod libs;

pub fn setup(config: &mut Config) -> Result<()> {
    project_name::prompt(config)?;
    project_description::prompt(config)?;
    stack::prompt(config)?;
    libs::prompt(config)?;
    tools::prompt(config)?;
    files::prompt(config)?;
    Ok(())
}
