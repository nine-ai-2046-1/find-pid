# 🔍 find-pid

一個 CLI 工具，用嚟根據端口或名稱搵進程，仲可以殺死佢哋。

## ✨ 功能

- 🔌 根據端口號搵進程
- 🔎 根據關鍵字搵進程名
- 💀 殺死搵到嘅進程（有確認提示）
- 🎨 有顏色嘅輸出，易睇啲
- 🛡️ 安全，有確認提示

## 📦 安裝

```bash
# 搵份 repo
git clone https://github.com/yourusername/find-pid.git
cd find-pid

# 起個 project
cargo build --release

# 個 binary 會喺 target/release/find-pid
```

## 🚀 點用

### 根據端口搵進程

```bash
find-pid -p 8080
```

### 根據名稱搵進程

```bash
find-pid -n "node"
```

### 根據端口或名稱搵進程

```bash
find-pid -p 8080 -n "node"
```

### 殺死進程（有確認）

```bash
find-pid -p 8080 -k
```

### 自動批准殺死

```bash
find-pid -p 8080 -k -y
```

## 📋 選項

| 選項 | 描述 |
|------|------|
| `-p, --port <PORT>` | 要搵嘅端口號 |
| `-n, --name <NAME>` | 要喺進程名搵嘅關鍵字 |
| `-k, --kill` | 殺死搵到嘅進程（有確認） |
| `-y, --yes` | 自動批准殺死，唔使確認 |
| `-h, --help` | 顯示幫助信息 |

## 📝 例子

```bash
# 搵所有用緊 port 3000 嘅進程
find-pid -p 3000

# 搵所有 Python 進程
find-pid -n "python"

# 殺死所有 Node.js 進程（有確認）
find-pid -n "node" -k

# 殺死所有用緊 port 8080 嘅進程（自動批准）
find-pid -p 8080 -k -y
```

## 🛠️ 開發

```bash
# 起個 project
cargo build

# 跑測試
cargo test

# 跑個 binary
cargo run -- -p 8080
```

## 📄 授權

MIT 授權
