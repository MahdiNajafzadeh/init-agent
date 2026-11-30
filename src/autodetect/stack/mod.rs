use anyhow::Result;
use crate::config::Config;

pub fn autodetect(config: &mut Config) -> Result<()> {
    if config.stack.is_none() {
        if let Some(lang) = &config.programming_language {
            // Very basic stack autodetect
            match lang.as_str() {
                "javascript" => config.stack = Some("Node.js".to_string()),
                "php" => config.stack = Some("PHP".to_string()),
                "python" => config.stack = Some("Python".to_string()),
                "rust" => config.stack = Some("Rust".to_string()),
                _ => {}
            }
        }
    }
    Ok(())
}
