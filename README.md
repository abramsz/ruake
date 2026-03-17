# Ruake

A modern cross-platform build tool written in Rust, similar to Make.

## Features

- **Cross-platform**: Works on Windows, macOS, and Linux
- **YAML Configuration**: Define tasks in `Ruake.yaml`
- **Task Dependencies**: Automatic dependency resolution
- **Built-in Commands**: Common file operations without shell dependency
- **Execution Time Tracking**: Display elapsed time for each command (3 decimal places)
- **Simple CLI**: Intuitive command-line interface with help display

## Installation

```bash
# Install via cargo
cargo install ruake

# Or build from source
cargo build --release

# The executable is located at target/release/ruake.exe
```

## Usage

```bash
# Show help (default behavior when no arguments provided)
ruake

# Run specific task
ruake build

# List all tasks
ruake tasks

# Show task details
ruake task build

# Show version
ruake version

# Enable verbose output
ruake -v build

# Use custom config file
ruake -f Custom.yaml test
```

## Configuration (Ruake.yaml)

```yaml
tasks:
  default:
    comment: Default task
    actions:
      - echo "Hello!"

  build:
    comment: Build the project
    actions:
      - echo "Building..."
      - mkdir -p dist

  test:
    comment: Run tests
    deps: [build]
    actions:
      - echo "Running tests..."

  clean:
    comment: Clean build artifacts
    actions:
      - rm -rf dist
```

## Built-in Commands

| Command | Description |
|---------|-------------|
| `pwd` | Print working directory |
| `echo "text"` | Print text |
| `echo "text" > file` | Redirect to file |
| `mkdir [-p] <path>` | Create directory (with parents) |
| `cp <src> <dest>` | Copy file |
| `mv <src> <dest>` | Move/rename file |
| `rm <path>` | Remove file or directory |
| `rmdir <path>` | Remove empty directory |
| `touch <file>` | Create empty file |
| `cat <file>` | Print file contents |
| `ls <path>` | List directory contents |
| `exists <path>` | Check if path exists (prints true/false) |

## Execution Time Display

After each command execution, the elapsed time is displayed:

```bash
$ ruake build
[1/2] build
Building...
  ⏱  0.001s
[2/2] build
   Compiling ruake...
  ⏱  2.814s
```

Time format: 3 decimal places in seconds (e.g., `0.252s`, `2.814s`)

## CLI Options

- `-v, --verbose`: Enable verbose output
- `-f, --file <FILE>`: Specify config file (default: Ruake.yaml)
- `-h, --help`: Print help information

## Example Output

```
Available tasks:

  tasks    List all tasks
  default  Default task - show help
  dev      Build debug binary
  clippy   Run clippy lints
  fmt      Format code
  check    Check code for errors
  clean    Clean build artifacts
  test     Run tests
  run      Run ruake
  build    Build release binary
```

## License

MIT
