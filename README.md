# Ruake

A modern cross-platform build tool written in Rust, similar to Make.

## Features

- **Cross-platform**: Works on Windows, macOS, and Linux
- **YAML Configuration**: Define tasks in `Ruake.yaml`
- **Task Dependencies**: Automatic dependency resolution
- **Built-in Commands**: Common file operations without shell dependency
- **Simple CLI**: Intuitive command-line interface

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
# Run default task
ruake

# Run specific task
ruake build

# List all tasks
ruake tasks

# Show task details
ruake task build

# Show version
ruake version
```

## Configuration (Ruake.yaml)

```yaml
tasks:
  default:
    actions:
      - echo "Hello!"

  build:
    comment: Build the project
    actions:
      - echo "Building..."
      - mkdir -p dist

  test:
    deps: [build]
    actions:
      - echo "Running tests..."

  clean:
    actions:
      - rm dist
```

## Built-in Commands

| Command | Description |
|---------|-------------|
| `pwd` | Print working directory |
| `echo "text"` | Print text |
| `echo "text" > file` | Redirect to file |
| `mkdir [-p] <path>` | Create directory |
| `cp <src> <dest>` | Copy file |
| `mv <src> <dest>` | Move/rename file |
| `rm <path>` | Remove file or directory |
| `rmdir <path>` | Remove empty directory |
| `touch <file>` | Create empty file |
| `cat <file>` | Print file contents |
| `ls <path>` | List directory contents |
| `exists <path>` | Check if path exists |

## CLI Options

- `-v, --verbose`: Enable verbose output
- `-f, --file <FILE>`: Specify config file (default: Ruake.yaml)

## License

MIT
