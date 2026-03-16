use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Task {
    #[serde(alias = "comment")]
    pub description: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
    #[serde(default)]
    pub actions: Vec<String>,
}

// YAML format: tasks:
#[derive(Debug, Clone, Deserialize)]
struct YamlRoot {
    tasks: HashMap<String, Task>,
}

// Also support flat format where each key is a task
#[derive(Debug, Clone, Deserialize)]
struct YamlFormat {
    #[serde(flatten)]
    tasks: HashMap<String, Task>,
}

pub struct RakefileParser {
    tasks: HashMap<String, Task>,
}

impl RakefileParser {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
        }
    }

    pub fn parse_file(&mut self, path: &Path) -> Result<HashMap<String, Task>> {
        let content = fs::read_to_string(path)?;
        
        // Parse as YAML
        if let Ok(yaml) = serde_yaml::from_str::<YamlRoot>(&content) {
            self.tasks = yaml.tasks;
            return Ok(self.tasks.clone());
        }
        
        // Try flat format
        if let Ok(yaml) = serde_yaml::from_str::<YamlFormat>(&content) {
            self.tasks = yaml.tasks;
            return Ok(self.tasks.clone());
        }
        
        Err(anyhow::anyhow!("Failed to parse {}", path.display()))
    }
}

impl Default for RakefileParser {
    fn default() -> Self {
        Self::new()
    }
}
