use anyhow::Result;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Config {
    project_name: String,
    project_description: String,
    stack: Option<String>,
    tools: HashMap<String, String>,
    libs: HashMap<String, String>,
    files: HashMap<String, File>,
    rules: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct File {
    description: String,
    permission: Permission,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Permission {
    read: String,
    write: String,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn read(&mut self, path: PathBuf) -> Result<Self> {
        todo!("implement read config file")
    }
    pub fn write(&self, path: PathBuf) -> Result<()> {
        todo!("implement write config file")
    }
}
