use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use console::Style;
use std::collections::HashMap;
use std::env;

mod parser;
mod executor;

use parser::RakefileParser;
use executor::TaskExecutor;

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
    
    // Find Rakefile
    let rakefile_path = find_rakefile(&cli.file)?;
    
    if cli.verbose {
        eprintln!("Using Rakefile: {}", rakefile_path.display());
    }

    // Parse Rakefile
    let mut parser = RakefileParser::new();
    let tasks = parser.parse_file(&rakefile_path)
        .with_context(|| format!("Failed to parse {}", rakefile_path.display()))?;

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

fn find_rakefile(filename: &str) -> Result<std::path::PathBuf> {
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

    Err(anyhow::anyhow!("Could not find {} in current directory or parents", filename))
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
            println!("{}: {}", bold.apply_to("Dependencies"), task.deps.join(", "));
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

fn run_task(tasks: &HashMap<String, parser::Task>, name: &str, _args: Vec<String>, verbose: bool) -> Result<()> {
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
