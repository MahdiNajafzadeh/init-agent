use anyhow::Context;
use anyhow::Result;
use std::path::PathBuf;

mod autodetect;
mod config;
mod setup;

const CONFIG_FILE_NAME: &str = "AGENTS.md";

fn get_file_path() -> Result<PathBuf> {
    let current_dir = std::env::current_dir().context("failed to get current_dir")?;
    let file_path = current_dir.join(CONFIG_FILE_NAME);
    Ok(file_path)
}

fn main() -> Result<()> {
    let file_path = get_file_path().context("failed to get config file path")?;
    let mut config = config::Config::default();
    let _ = config.read(file_path.clone());
    let _ = autodetect::autodetect(&mut config);
    let _ = setup::setup(&mut config);
    let _ = config.write(file_path.clone());
    Ok(())
}
