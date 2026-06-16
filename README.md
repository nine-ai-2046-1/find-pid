# 🔍 find-pid

A CLI tool to find processes by port or name, with optional kill functionality.

## ✨ Features

- 🔌 Find processes by port number
- 🔎 Find processes by name keyword
- 💀 Kill found processes with confirmation
- 🎨 Colorful output for better readability
- 🛡️ Safe with confirmation prompts

## 📦 Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/find-pid.git
cd find-pid

# Build the project
cargo build --release

# The binary will be at target/release/find-pid
```

## 🚀 Usage

### Find processes by port

```bash
find-pid -p 8080
```

### Find processes by name

```bash
find-pid -n "node"
```

### Find processes by port OR name

```bash
find-pid -p 8080 -n "node"
```

### Kill processes (with confirmation)

```bash
find-pid -p 8080 -k
```

### Auto-approve kill

```bash
find-pid -p 8080 -k -y
```

## 📋 Options

| Option | Description |
|--------|-------------|
| `-p, --port <PORT>` | Port number to search for |
| `-n, --name <NAME>` | Keyword to search in process name |
| `-k, --kill` | Kill found processes (with confirmation) |
| `-y, --yes` | Auto-approve kill without confirmation |
| `-h, --help` | Print help information |

## 📝 Examples

```bash
# Find all processes using port 3000
find-pid -p 3000

# Find all Python processes
find-pid -n "python"

# Kill all Node.js processes (with confirmation)
find-pid -n "node" -k

# Kill all processes on port 8080 (auto-approve)
find-pid -p 8080 -k -y
```

## 🛠️ Development

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run the binary
cargo run -- -p 8080
```

## 📄 License

MIT License
