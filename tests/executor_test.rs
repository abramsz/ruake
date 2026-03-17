//! Executor tests for Ruake task execution

use ruake::executor::TaskExecutor;
use ruake::parser::Task;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use tempfile::{NamedTempFile, tempdir};

#[test]
fn test_executor_execute_nonexistent_task() {
    let tasks: HashMap<String, Task> = HashMap::new();
    let mut executor = TaskExecutor::new(&tasks, false);

    let result = executor.execute("nonexistent");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not found"));
}

#[test]
fn test_executor_execute_empty_actions() {
    let mut tasks = HashMap::new();
    tasks.insert(
        "empty".to_string(),
        Task {
            description: Some("Empty task".to_string()),
            deps: vec![],
            actions: vec![],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("empty");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_with_builtin_echo() {
    let mut tasks = HashMap::new();
    tasks.insert(
        "hello".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec!["echo Hello World".to_string()],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("hello");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_with_deps() {
    let mut tasks = HashMap::new();
    
    // Task with dependency
    tasks.insert(
        "build".to_string(),
        Task {
            description: None,
            deps: vec!["prepare".to_string()],
            actions: vec!["echo Building...".to_string()],
        },
    );
    
    // Dependency task
    tasks.insert(
        "prepare".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec!["echo Preparing...".to_string()],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("build");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_mkdir_and_touch() {
    let temp_dir = tempdir().unwrap();
    let test_dir = temp_dir.path().join("test_dir");
    let test_file = temp_dir.path().join("test.txt");

    let mut tasks = HashMap::new();
    tasks.insert(
        "setup".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec![
                format!("mkdir {}", test_dir.to_str().unwrap()),
                format!("touch {}", test_file.to_str().unwrap()),
            ],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("setup");

    assert!(result.is_ok());
    assert!(test_dir.exists());
    assert!(test_file.exists());
}

#[test]
fn test_executor_execute_cp_mv_rm() {
    let temp_dir = tempdir().unwrap();
    let source_file = temp_dir.path().join("source.txt");
    let dest_file = temp_dir.path().join("dest.txt");
    let moved_file = temp_dir.path().join("moved.txt");

    // Create source file
    fs::write(&source_file, "test content").unwrap();

    let mut tasks = HashMap::new();
    tasks.insert(
        "fileops".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec![
                format!("cp {} {}", source_file.to_str().unwrap(), dest_file.to_str().unwrap()),
                format!("mv {} {}", dest_file.to_str().unwrap(), moved_file.to_str().unwrap()),
                format!("rm {}", source_file.to_str().unwrap()),
            ],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("fileops");

    assert!(result.is_ok());
    assert!(!source_file.exists()); // Should be removed
    assert!(!dest_file.exists());   // Should be moved
    assert!(moved_file.exists());   // Final location
}

#[test]
fn test_executor_execute_echo_redirect() {
    let temp_dir = tempdir().unwrap();
    let output_file = temp_dir.path().join("output.txt");

    let mut tasks = HashMap::new();
    tasks.insert(
        "redirect".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec![format!("echo \"Hello File\" > {}", output_file.to_str().unwrap())],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("redirect");

    assert!(result.is_ok());
    assert!(output_file.exists());
    
    let content = fs::read_to_string(&output_file).unwrap();
    assert_eq!(content, "Hello File");
}

#[test]
fn test_executor_verbose_mode() {
    let mut tasks = HashMap::new();
    tasks.insert(
        "verbose_test".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec!["echo Verbose Test".to_string()],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, true);
    let result = executor.execute("verbose_test");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_pwd() {
    let mut tasks = HashMap::new();
    tasks.insert(
        "pwd_test".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec!["pwd".to_string()],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("pwd_test");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_cat() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(b"test content for cat").unwrap();
    let file_path = file.path().to_str().unwrap();

    let mut tasks = HashMap::new();
    tasks.insert(
        "cat_test".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec![format!("cat {}", file_path)],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("cat_test");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_ls() {
    let temp_dir = tempdir().unwrap();
    let dir_path = temp_dir.path().to_str().unwrap();

    let mut tasks = HashMap::new();
    tasks.insert(
        "ls_test".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec![format!("ls {}", dir_path)],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("ls_test");

    assert!(result.is_ok());
}

#[test]
fn test_executor_execute_exists() {
    let mut tasks = HashMap::new();
    tasks.insert(
        "exists_test".to_string(),
        Task {
            description: None,
            deps: vec![],
            actions: vec!["exists Cargo.toml".to_string()],
        },
    );

    let mut executor = TaskExecutor::new(&tasks, false);
    let result = executor.execute("exists_test");

    assert!(result.is_ok());
}
