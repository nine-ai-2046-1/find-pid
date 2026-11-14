# 🔍 find-pid

A CLI tool to find processes by port or name, with optional kill functionality.

## ✨ Features

- 🔌 Find processes by port number
- 🔎 Find processes by name keyword
- 💀 Kill found processes with confirmation
- 🎨 Colorful output for better readability
- 🛡️ Safe with confirmation prompts

## 📦 Installation

### macOS — download a prebuilt binary (no clone, no Rust)

| Your Mac | Download |
|---|---|
| Apple Silicon (M1/M2/M3/M4) | [`find-pid-0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/nine-ai-2046-1/find-pid/releases/download/v0.1.0/find-pid-0.1.0-aarch64-apple-darwin.tar.gz) |
| Intel | [`find-pid-0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/nine-ai-2046-1/find-pid/releases/download/v0.1.0/find-pid-0.1.0-x86_64-apple-darwin.tar.gz) |

Not sure which one? Run `uname -m`: `arm64` = Apple Silicon, `x86_64` = Intel.

All releases: https://github.com/nine-ai-2046-1/find-pid/releases

```bash
# Apple Silicon (swap the filename for Intel)
curl -L -o find-pid.tar.gz \
  https://github.com/nine-ai-2046-1/find-pid/releases/download/v0.1.0/find-pid-0.1.0-aarch64-apple-darwin.tar.gz

tar -xzf find-pid.tar.gz
cd find-pid-0.1.0-aarch64-apple-darwin
./find-pid --help
```

Each release also ships a `.sha256` sidecar so you can verify the archive:

```bash
shasum -a 256 -c find-pid-0.1.0-aarch64-apple-darwin.tar.gz.sha256
```

**If macOS refuses to open it:** the binary is unsigned, so browser-downloaded copies get a quarantine flag. Clear it (no admin rights needed):

```bash
xattr -d com.apple.quarantine ./find-pid
```

Downloading with `curl` avoids the flag entirely. Building from source also produces an unflagged binary.

Optional — put it on your `PATH`:

```bash
mkdir -p ~/bin && mv find-pid ~/bin/
```

### Linux / Windows

No prebuilt binaries are published for these platforms — build from source (see below), or open an issue if you want them.

### Build from source (any platform)

```bash
git clone https://github.com/nine-ai-2046-1/find-pid
cd find-pid
cargo build --release --locked
# Binary: target/release/find-pid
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
