use anyhow::Result;
use crate::config::Config;

pub mod project_name;
pub mod project_description;
pub mod stack;
pub mod tools;
pub mod files;

pub fn setup(config: &mut Config) -> Result<()> {
    todo!("implement sub-function to use in this function");
    // let _ = project_name::prompt(config).context("faild to setup {}")?;
    // let _ = project_description::prompt(config).context("faild to setup {}")?;
    // let _ = stack::prompt(config).context("faild to setup {}")?;
    // let _ = tools::prompt(config).context("faild to setup {}")?;
    // let _ = files::prompt(config).context("faild to setup {}")?;
    Ok(())
}
