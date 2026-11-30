use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use serde_yaml;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Config {
    pub project_name: String,
    pub project_description: String,
    pub programming_language: Option<String>,
    pub stack: Option<String>,
    pub tools: HashMap<String, String>,
    pub libs: HashMap<String, String>,
    pub files: HashMap<String, File>,
    pub rules: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct File {
    pub description: String,
    pub permission: Permission,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Permission {
    pub read: String,
    pub write: String,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn read(&mut self, path: PathBuf) -> Result<()> {
        let content = fs::read_to_string(&path)?;
        let new_config: Config = serde_yaml::from_str(&content).map_err(|e| anyhow::anyhow!("Failed to deserialize config: {}", e))?;
        *self = new_config;
        Ok(())
    }
    pub fn write(&self, path: PathBuf) -> Result<()> {
        let content = serde_yaml::to_string(self).map_err(|e| anyhow::anyhow!("Failed to serialize config: {}", e))?;
        fs::write(&path, content)?;
        Ok(())
    }
}
