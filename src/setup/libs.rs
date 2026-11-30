use std::collections::HashMap;

use crate::config::Config;
use anyhow::{Context, Result};
use inquire::{Confirm, MultiSelect, Text};

pub fn prompt(config: &mut Config) -> Result<()> {
    if !config.libs.is_empty() {
        let mut defs: Vec<usize> = Vec::new();
        for index in 0..config.libs.len() {
            defs.push(index);
        }
        let libs = MultiSelect::new(
            "Select Libraries",
            config.libs.iter().map(|(k, _)| k).collect(),
        )
        .with_default(defs.as_slice())
        .prompt()
        .context("Failed to prompt for library description")?
        .iter()
        .filter_map(|k| if k.trim().len() > 0 { Some(k.trim()) } else { None })
        .filter_map(|k| config.libs.get_key_value(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<HashMap<String, String>>();
        config.libs = libs;
    }
    let confirm = Confirm::new("Add new Library ?")
        .with_default(false)
        .prompt()
        .context("Failed to prompt Confirm to Add Library")?;
    if confirm {
        loop {
            let name = Text::new("Library Name")
                .prompt()
                .context("Failed to prompt for library name")?;
            let desc = Text::new("Library Description")
                .with_default("no-description")
                .prompt()
                .context("Failed to prompt for library description")?;
            config.libs.insert(name, desc);
        }
    }
    Ok(())
}
