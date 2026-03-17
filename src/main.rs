use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use console::Style;
use std::collections::HashMap;
use std::env;

mod executor;
mod parser;

use executor::TaskExecutor;
use parser::RuakeFileParser;

#[derive(Parser)]
#[command(name = "ruake")]
#[command(about = "A modern cross-platform build tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Task to run (runs default task if omitted)
    task: Option<String>,

    #[arg(short, long, global = true)]
    verbose: bool,

    #[arg(short, long, global = true, default_value = "Ruake.yaml")]
    file: String,
}

#[derive(Subcommand)]
enum Commands {
    /// List all available tasks
    Tasks,
    /// Show task details
    Task { name: String },
    /// Show version info
    Version,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Find RuakeFile
    let ruakefile_path = find_ruakefile(&cli.file)?;

    if cli.verbose {
        eprintln!("Using RuakeFile: {}", ruakefile_path.display());
    }

    // Parse RuakeFile
    let mut parser = RuakeFileParser::new();
    let tasks = parser
        .parse_file(&ruakefile_path)
        .with_context(|| format!("Failed to parse {}", ruakefile_path.display()))?;

    // Handle subcommands first
    if let Some(cmd) = cli.command {
        match cmd {
            Commands::Tasks => {
                list_tasks(&tasks);
                return Ok(());
            }
            Commands::Task { name } => {
                show_task(&tasks, &name);
                return Ok(());
            }
            Commands::Version => {
                println!("ruake v{}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
        }
    }

    // No subcommand, check for task argument
    if let Some(task_name) = cli.task {
        run_task(&tasks, &task_name, vec![], cli.verbose)?;
        return Ok(());
    }

    // No task specified, try to run default
    run_default_task(&tasks, cli.verbose)?;

    Ok(())
}

fn find_ruakefile(filename: &str) -> Result<std::path::PathBuf> {
    // Check current directory first
    let current = env::current_dir()?;
    let path = current.join(filename);
    if path.exists() {
        return Ok(path);
    }

    // Check parent directories
    let mut path = current.clone();
    loop {
        let candidate = path.join(filename);
        if candidate.exists() {
            return Ok(candidate);
        }
        if !path.pop() {
            break;
        }
    }

    Err(anyhow::anyhow!(
        "Could not find {} in current directory or parents",
        filename
    ))
}

fn list_tasks(tasks: &HashMap<String, parser::Task>) {
    let cyan = Style::new().cyan();

    println!("\nAvailable tasks:\n");

    for (name, task) in tasks {
        let description = task.description.as_deref().unwrap_or("");
        println!("  {}  {}", cyan.apply_to(name), description);
    }

    println!();
}

#[allow(dead_code)]
fn show_task(tasks: &HashMap<String, parser::Task>, name: &str) {
    let green = Style::new().green();
    let bold = Style::new().bold();
    let yellow = Style::new().yellow();

    if let Some(task) = tasks.get(name) {
        println!("Task: {}", green.apply_to(name));
        if let Some(desc) = &task.description {
            println!("Description: {}", desc);
        }
        if !task.deps.is_empty() {
            println!(
                "{}: {}",
                bold.apply_to("Dependencies"),
                task.deps.join(", ")
            );
        }
        if !task.actions.is_empty() {
            println!("\n{}:", bold.apply_to("Actions"));
            for action in &task.actions {
                println!("  {}", yellow.apply_to(action));
            }
        }
    } else {
        eprintln!("Task '{}' not found", name);
    }
}

fn run_task(
    tasks: &HashMap<String, parser::Task>,
    name: &str,
    _args: Vec<String>,
    verbose: bool,
) -> Result<()> {
    let mut executor = TaskExecutor::new(tasks, verbose);
    executor.execute(name)
}

fn run_default_task(tasks: &HashMap<String, parser::Task>, verbose: bool) -> Result<()> {
    // Look for "default" task
    if tasks.contains_key("default") {
        let mut executor = TaskExecutor::new(tasks, verbose);
        executor.execute("default")
    } else {
        Err(anyhow::anyhow!("No default task defined"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parse_no_args() {
        let cli = Cli::parse_from(["ruake"]);
        assert!(cli.command.is_none());
        assert!(cli.task.is_none());
        assert!(!cli.verbose);
        assert_eq!(cli.file, "Ruake.yaml");
    }

    #[test]
    fn test_cli_parse_with_task_name() {
        let cli = Cli::parse_from(["ruake", "build"]);
        assert!(cli.command.is_none());
        assert_eq!(cli.task, Some("build".to_string()));
    }

    #[test]
    fn test_cli_parse_with_verbose() {
        let cli = Cli::parse_from(["ruake", "-v"]);
        assert!(cli.verbose);
    }

    #[test]
    fn test_cli_parse_with_custom_file() {
        let cli = Cli::parse_from(["ruake", "-f", "Custom.yaml"]);
        assert_eq!(cli.file, "Custom.yaml");
    }

    #[test]
    fn test_cli_parse_tasks_subcommand() {
        let cli = Cli::parse_from(["ruake", "tasks"]);
        assert!(matches!(cli.command, Some(Commands::Tasks)));
    }

    #[test]
    fn test_cli_parse_task_subcommand() {
        let cli = Cli::parse_from(["ruake", "task", "build"]);
        assert!(matches!(cli.command, Some(Commands::Task { name }) if name == "build"));
    }

    #[test]
    fn test_cli_parse_version_subcommand() {
        let cli = Cli::parse_from(["ruake", "version"]);
        assert!(matches!(cli.command, Some(Commands::Version)));
    }

    #[test]
    fn test_run_default_task_with_default_defined() {
        let mut tasks = HashMap::new();
        tasks.insert(
            "default".to_string(),
            parser::Task {
                description: Some("Default task".to_string()),
                deps: vec![],
                actions: vec!["echo default".to_string()],
            },
        );

        let result = run_default_task(&tasks, false);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_default_task_without_default() {
        let tasks: HashMap<String, parser::Task> = HashMap::new();
        let result = run_default_task(&tasks, false);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("No default task"));
    }

    #[test]
    fn test_list_tasks_empty() {
        let tasks: HashMap<String, parser::Task> = HashMap::new();
        // Just verify it doesn't panic
        list_tasks(&tasks);
    }

    #[test]
    fn test_list_tasks_with_tasks() {
        let mut tasks = HashMap::new();
        tasks.insert(
            "build".to_string(),
            parser::Task {
                description: Some("Build the project".to_string()),
                deps: vec![],
                actions: vec![],
            },
        );
        
        // Just verify it doesn't panic
        list_tasks(&tasks);
    }

    #[test]
    fn test_show_task_existing() {
        let mut tasks = HashMap::new();
        tasks.insert(
            "build".to_string(),
            parser::Task {
                description: Some("Build task".to_string()),
                deps: vec!["clean".to_string()],
                actions: vec!["cargo build".to_string()],
            },
        );

        // Just verify it doesn't panic
        show_task(&tasks, "build");
    }

    #[test]
    fn test_show_task_nonexistent() {
        let tasks: HashMap<String, parser::Task> = HashMap::new();
        // Just verify it doesn't panic and prints error
        show_task(&tasks, "nonexistent");
    }
}
