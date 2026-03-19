use crate::parser::Task;
use anyhow::{Context, Result};
use console::Style;
use std::collections::{HashMap, HashSet};
use std::process::{Command, Stdio};
use std::time::Instant;

/// Built-in cross-platform commands
pub mod builtin {
    use std::fs;
    use std::path::Path;

    #[allow(dead_code)]
    pub fn cp(source: &str, dest: &str) -> std::io::Result<()> {
        fs::copy(source, dest)?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn rm(path: &str) -> std::io::Result<()> {
        let p = Path::new(path);
        if p.is_dir() {
            fs::remove_dir_all(p)?;
        } else {
            fs::remove_file(p)?;
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn rmdir(path: &str) -> std::io::Result<()> {
        fs::remove_dir(Path::new(path))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn mkdir(path: &str, parents: bool) -> std::io::Result<()> {
        if parents {
            fs::create_dir_all(path)?;
        } else {
            fs::create_dir(path)?;
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn mv(source: &str, dest: &str) -> std::io::Result<()> {
        fs::rename(source, dest).or_else(|_| {
            // If rename fails (cross-device), copy and delete
            fs::copy(source, dest)?;
            fs::remove_file(source)
        })
    }

    #[allow(dead_code)]
    pub fn touch(path: &str) -> std::io::Result<()> {
        if !Path::new(path).exists() {
            fs::write(path, "")?;
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn cat(path: &str) -> std::io::Result<String> {
        fs::read_to_string(path)
    }

    #[allow(dead_code)]
    pub fn pwd() -> std::io::Result<String> {
        Ok(std::env::current_dir()?.to_string_lossy().to_string())
    }

    #[allow(dead_code)]
    pub fn ls(path: &str) -> std::io::Result<Vec<String>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            entries.push(entry.file_name().to_string_lossy().to_string());
        }
        Ok(entries)
    }

    #[allow(dead_code)]
    pub fn exists(path: &str) -> bool {
        Path::new(path).exists()
    }
}

pub struct TaskExecutor<'a> {
    tasks: &'a HashMap<String, Task>,
    verbose: bool,
    executed: HashSet<String>,
}

impl<'a> TaskExecutor<'a> {
    pub fn new(tasks: &'a HashMap<String, Task>, verbose: bool) -> Self {
        Self {
            tasks,
            verbose,
            executed: HashSet::new(),
        }
    }

    pub fn execute(&mut self, task_name: &str) -> Result<()> {
        self.execute_task(task_name)
    }

    fn execute_task(&mut self, task_name: &str) -> Result<()> {
        // Check if task exists
        let task = self
            .tasks
            .get(task_name)
            .with_context(|| format!("Task '{}' not found", task_name))?;

        // Execute dependencies first
        for dep in &task.deps {
            if !self.executed.contains(dep) {
                self.execute_task(dep)?;
            }
        }

        // Execute task actions
        self.run_actions(task, task_name)?;

        self.executed.insert(task_name.to_string());
        Ok(())
    }

    fn run_actions(&self, task: &Task, task_name: &str) -> Result<()> {
        if task.actions.is_empty() {
            if self.verbose {
                eprintln!("Task '{}' has no actions", task_name);
            }
            return Ok(());
        }

        let bold = Style::new().bold();
        let green = Style::new().green();
        let yellow = Style::new().yellow();

        for (idx, action) in task.actions.iter().enumerate() {
            let action_num = idx + 1;
            let start = Instant::now();

            println!(
                "[{}] {}",
                bold.apply_to(&format!("{}/{}", action_num, task.actions.len())),
                green.apply_to(task_name)
            );

            if self.verbose {
                println!("  {} {}", yellow.apply_to("$"), action);
            }

            // Try to execute as built-in command first
            if let Some(result) = self.try_builtin(action) {
                result.with_context(|| format!("Built-in command failed: {}", action))?;
                let duration = start.elapsed();
                println!("  {} {:.3}s", yellow.apply_to("⏱"), duration.as_secs_f64());
                continue;
            }

            // Execute as shell command
            let result = if cfg!(target_os = "windows") {
                // Use PowerShell on Windows for better argument parsing
                // -NoProfile: Don't load user profile for cleaner output
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", action])
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit())
                    .status()
            } else {
                Command::new("sh")
                    .args(["-c", action])
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit())
                    .status()
            };

            match result {
                Ok(status) => {
                    if !status.success() {
                        return Err(anyhow::anyhow!("Task '{}' failed with exit code: {:?}", task_name, status.code()));
                    }
                    let duration = start.elapsed();
                    println!("  {}  {:.3}s", yellow.apply_to("⏱"), duration.as_secs_f64());
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("Failed to execute action '{}': {}", action, e));
                }
            }
        }

        Ok(())
    }

    /// Try to execute a built-in command
    fn try_builtin(&self, action: &str) -> Option<Result<()>> {
        let action = action.trim();

        // cp source dest
        if let Some(args) = action.strip_prefix("cp ") {
            let args: Vec<&str> = args.split_whitespace().collect();
            if args.len() >= 2 {
                let (source, dest) = (args[0], args[1]);
                if self.verbose {
                    println!("  [builtin] cp {} -> {}", source, dest);
                }
                return Some(builtin::cp(source, dest).map_err(|e| anyhow::anyhow!(e)));
            }
        }

        // rm path
        if let Some(path) = action.strip_prefix("rm ") {
            if self.verbose {
                println!("  [builtin] rm {}", path);
            }
            return Some(builtin::rm(path).map_err(|e| anyhow::anyhow!(e)));
        }

        // rmdir path
        if let Some(path) = action.strip_prefix("rmdir ") {
            if self.verbose {
                println!("  [builtin] rmdir {}", path);
            }
            return Some(builtin::rmdir(path).map_err(|e| anyhow::anyhow!(e)));
        }

        // mkdir [-p] path
        if let Some(args) = action.strip_prefix("mkdir ") {
            let (parents, path) = if args.starts_with("-p ") {
                (true, args.trim_start_matches("-p "))
            } else {
                (false, args)
            };
            if self.verbose {
                println!("  [builtin] mkdir{} {}", if parents { " -p" } else { "" }, path);
            }
            return Some(builtin::mkdir(path, parents).map_err(|e| anyhow::anyhow!(e)));
        }

        // mv source dest
        if let Some(args) = action.strip_prefix("mv ") {
            let args: Vec<&str> = args.split_whitespace().collect();
            if args.len() >= 2 {
                let (source, dest) = (args[0], args[1]);
                if self.verbose {
                    println!("  [builtin] mv {} -> {}", source, dest);
                }
                return Some(builtin::mv(source, dest).map_err(|e| anyhow::anyhow!(e)));
            }
        }

        // touch path
        if let Some(path) = action.strip_prefix("touch ") {
            if self.verbose {
                println!("  [builtin] touch {}", path);
            }
            return Some(builtin::touch(path).map_err(|e| anyhow::anyhow!(e)));
        }

        // echo text [> file]
        if let Some(args) = action.strip_prefix("echo ") {
            // Check for redirection
            if let Some(pos) = args.find(" > ") {
                let text = &args[..pos];
                let file = args[pos + 3..].trim();
                let text = text.trim_matches('"').trim_matches('\'');
                if self.verbose {
                    println!("  [builtin] echo \"{}\" > {}", text, file);
                }
                return Some(std::fs::write(file, text).map_err(|e| anyhow::anyhow!(e)));
            }

            // No redirection, just print
            let text = args.trim_matches('"').trim_matches('\'');
            println!("{}", text);
            return Some(Ok(()));
        }

        // pwd - print working directory
        if action == "pwd" {
            if self.verbose {
                println!("  [builtin] pwd");
            }
            match builtin::pwd() {
                Ok(path) => {
                    println!("{}", path);
                    return Some(Ok(()));
                }
                Err(e) => {
                    return Some(Err(anyhow::anyhow!(e)));
                }
            }
        }

        // cat - print file contents
        if let Some(path) = action.strip_prefix("cat ") {
            if self.verbose {
                println!("  [builtin] cat {}", path);
            }
            return Some(
                builtin::cat(path)
                    .map(|content| {
                        print!("{}", content);
                    })
                    .map_err(|e| anyhow::anyhow!(e)),
            );
        }

        // ls - list directory contents
        if let Some(path) = action.strip_prefix("ls ") {
            if self.verbose {
                println!("  [builtin] ls {}", path);
            }
            return Some(
                builtin::ls(path)
                    .map(|entries| {
                        for entry in entries {
                            println!("{}", entry);
                        }
                    })
                    .map_err(|e| anyhow::anyhow!(e)),
            );
        }

        // exists - check if path exists
        if let Some(path) = action.strip_prefix("exists ") {
            if self.verbose {
                println!("  [builtin] exists {}", path);
            }
            let result = builtin::exists(path);
            println!("{}", result);
            return Some(Ok(()));
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_exists_directly() {
        assert!(builtin::exists("Cargo.toml"));
        assert!(!builtin::exists("nonexistent_xyz.txt"));
    }

    #[test]
    fn test_try_builtin_echo() {
        let tasks: HashMap<String, Task> = HashMap::new();
        let executor = TaskExecutor::new(&tasks, false);

        // Should return Some(Ok(())) for echo command
        let result = executor.try_builtin("echo Hello");
        assert!(result.is_some());
        assert!(result.unwrap().is_ok());
    }

    #[test]
    fn test_try_builtin_nonexistent_returns_none() {
        let tasks: HashMap<String, Task> = HashMap::new();
        let executor = TaskExecutor::new(&tasks, false);

        // Should return None for unknown command
        let result = executor.try_builtin("unknown_command xyz");
        assert!(result.is_none());
    }
}
