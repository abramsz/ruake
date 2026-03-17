//! Parser tests for Ruake YAML configuration

use ruake::parser::RuakeFileParser;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_parse_yaml_root_format() {
    let yaml_content = "tasks:\n  default:\n    comment: Default task\n    actions:\n      - echo hello\n";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(yaml_content.as_bytes()).unwrap();

    let mut parser = RuakeFileParser::new();
    let tasks = parser.parse_file(file.path()).unwrap();

    assert!(tasks.contains_key("default"));
    assert_eq!(tasks["default"].description.as_deref(), Some("Default task"));
}

#[test]
fn test_parse_with_deps() {
    let yaml_content =
        "tasks:\n  build:\n    deps:\n      - clean\n    actions:\n      - cargo build\n  clean:\n    actions:\n      - cargo clean\n";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(yaml_content.as_bytes()).unwrap();

    let mut parser = RuakeFileParser::new();
    let tasks = parser.parse_file(file.path()).unwrap();

    assert_eq!(tasks["build"].deps, vec!["clean"]);
}

#[test]
fn test_parse_multiple_actions() {
    let yaml_content = "tasks:\n  build:\n    actions:\n      - cargo clean\n      - cargo build\n      - cargo test\n";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(yaml_content.as_bytes()).unwrap();

    let mut parser = RuakeFileParser::new();
    let tasks = parser.parse_file(file.path()).unwrap();

    assert_eq!(tasks["build"].actions.len(), 3);
}

#[test]
fn test_parse_empty_task() {
    let yaml_content = "tasks:\n  empty:\n    comment: Empty task\n";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(yaml_content.as_bytes()).unwrap();

    let mut parser = RuakeFileParser::new();
    let tasks = parser.parse_file(file.path()).unwrap();

    assert!(tasks.contains_key("empty"));
    assert!(tasks["empty"].actions.is_empty());
}

#[test]
fn test_parser_new() {
    let _parser = RuakeFileParser::new();
}

#[test]
fn test_parse_missing_tasks_fails() {
    let yaml_content = "build:\n  comment: Build task\n  actions:\n    - cargo build\n";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(yaml_content.as_bytes()).unwrap();

    let mut parser = RuakeFileParser::new();
    let result = parser.parse_file(file.path());

    assert!(result.is_err());
}
