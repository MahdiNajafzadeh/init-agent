use anyhow::Result;

use crate::config::Config;

pub mod project_description;
pub mod project_name;
pub mod stack;

pub fn autodetect(config: &mut Config) -> Result<()> {
    todo!("implement this sub-function");
    // project_name::autodetect(config).context("failed to autodetect project_name")?;
    // project_description::autodetect(config).context("failed to autodetect project_description")?;
    // stack::autodetect(config).context("failed to autodetect stack")?;
    Ok(())
}
