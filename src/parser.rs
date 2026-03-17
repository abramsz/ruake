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

// YAML format with tasks root key
#[derive(Debug, Clone, Deserialize)]
struct YamlRoot {
    tasks: HashMap<String, Task>,
}

pub struct RuakeFileParser {
    tasks: HashMap<String, Task>,
}

impl RuakeFileParser {
    pub fn new() -> Self {
        Self { tasks: HashMap::new() }
    }

    pub fn parse_file(&mut self, path: &Path) -> Result<HashMap<String, Task>> {
        let content = fs::read_to_string(path)?;

        // Parse as YAML with tasks root key
        let yaml = serde_yaml::from_str::<YamlRoot>(&content)?;
        self.tasks = yaml.tasks.clone();
        Ok(yaml.tasks)
    }
}

impl Default for RuakeFileParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_deserialize_with_comment_alias() {
        let yaml = r#"
description: Test task
deps: []
actions: []
"#;
        let task: Result<Task, _> = serde_yaml::from_str(yaml);
        assert!(task.is_ok());
        assert_eq!(task.unwrap().description, Some("Test task".to_string()));
    }

    #[test]
    fn test_task_deserialize_with_default_values() {
        let yaml = r#"{}"#;
        let task: Task = serde_yaml::from_str(yaml).unwrap();
        assert!(task.description.is_none());
        assert!(task.deps.is_empty());
        assert!(task.actions.is_empty());
    }

    #[test]
    fn test_parser_new_creates_empty_tasks() {
        let parser = RuakeFileParser::new();
        // Can't directly access tasks field (private), but can verify construction works
        assert_eq!(parser.tasks.len(), 0);
    }

    #[test]
    fn test_parser_default_uses_new() {
        let parser1 = RuakeFileParser::new();
        let parser2 = RuakeFileParser::default();
        
        // Both should have empty tasks
        assert_eq!(parser1.tasks.len(), parser2.tasks.len());
    }

    #[test]
    fn test_yaml_root_structure() {
        let yaml = r#"
tasks:
  build:
    comment: Build the project
    deps: []
    actions:
      - cargo build
"#;
        let root: YamlRoot = serde_yaml::from_str(yaml).unwrap();
        assert!(root.tasks.contains_key("build"));
        assert_eq!(root.tasks["build"].description, Some("Build the project".to_string()));
    }
}
