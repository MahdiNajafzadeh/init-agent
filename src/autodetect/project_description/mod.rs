use anyhow::Result;
use crate::config::Config;

pub mod javascript;
pub mod php;
pub mod python;
pub mod rust;


pub fn autodetect(config: &mut Config) -> Result<()> {
    todo!("implement autodetect project_description function");
    // javascript::autodetect();
    // php::autodetect();
    // python::autodetect();
    // rust::autodetect();
    Ok(())
}
