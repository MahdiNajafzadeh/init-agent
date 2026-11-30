use std::collections::HashMap;

use crate::config::Config;
use anyhow::{Context, Result};
use inquire::{Confirm, MultiSelect, Text};

pub fn prompt(config: &mut Config) -> Result<()> {
    if !config.tools.is_empty() {
        let mut defs: Vec<usize> = Vec::new();
        for index in 0..config.tools.len() {
            defs.push(index);
        }
        let tools = MultiSelect::new(
            "Select Tools",
            config.tools.iter().map(|(k, _)| k).collect(),
        )
        .with_default(defs.as_slice())
        .prompt()
        .context("Failed to prompt for tool description")?
        .iter()
        .filter_map(|k| if k.trim().len() > 0 { Some(k.trim()) } else { None })
        .filter_map(|k| config.tools.get_key_value(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<HashMap<String, String>>();
        config.tools = tools;
    }
    let confirm = Confirm::new("Add new Tool ?")
        .with_default(false)
        .prompt()
        .context("Failed to prompt Confirm to Add Tool")?;
    if confirm {
        loop {
            let name = Text::new("Tool Name")
                .prompt()
                .context("Failed to prompt for tool name")?;
            let desc = Text::new("Tool Description")
                .with_default("no-description")
                .prompt()
                .context("Failed to prompt for tool description")?;
            config.tools.insert(name, desc);
        }
    }
    Ok(())
}
