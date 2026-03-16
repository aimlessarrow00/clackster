use core::fmt;
use serde_yaml;
use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub services: HashMap<String, ServiceConfig>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ServiceConfig {
    #[serde(default)]
    pub container_name: String,
    #[serde(default)]
    pub restart: String,
    pub image: String,
    #[serde(default)]
    pub expose: Vec<String>,
    #[serde(default)]
    pub env_file: String,
    #[serde(default)]
    pub environment: HashMap<String, String>,
    #[serde(default)]
    pub labels: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
pub struct HealthCheck {
    pub test: String,
    pub interval: String,
    pub timeout: String,
    pub retries: u32,
}

#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse(serde_yaml::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(_) => write!(f, "Failed to open config"),
            ConfigError::Parse(_) => write!(f, "Failed to parse config"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(err: std::io::Error) -> Self {
        ConfigError::Io(err)
    }
}

impl From<serde_yaml::Error> for ConfigError {
    fn from(err: serde_yaml::Error) -> Self {
        ConfigError::Parse(err)
    }
}

pub fn load(path: &str) -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    Ok(config)
}
