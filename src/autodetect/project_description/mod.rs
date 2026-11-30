use anyhow::Result;
use crate::config::Config;

pub mod javascript;
pub mod php;
pub mod python;
pub mod rust;


pub fn autodetect(config: &mut Config) -> Result<()> {
    javascript::autodetect(config)?;
    php::autodetect(config)?;
    python::autodetect(config)?;
    rust::autodetect(config)?;
    Ok(())
}
