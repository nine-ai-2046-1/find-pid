## Why

開發者經常需要查找使用特定端口嘅進程，或者根據關鍵字搵進程，然後決定係咪要殺死佢哋。現有工具（如 lsof、netstat）需要組合多個命令同手動過濾，效率唔高。我哋需要一個整合嘅 CLI 工具，簡化呢個工作流程。

## What Changes

- 建立全新嘅 `find-pid` CLI 工具
- 支持通過端口號查找進程（`-p` 參數）
- 支持通過關鍵字查找進程名（`-n` 參數）
- 支持組合端口同關鍵字查找（OR 邏輯）
- 支持殺死找到嘅進程（`-k` 參數），帶確認提示
- 支持自動批准殺死操作（`-y` 參數）
- 輸出格式：pid 固定寬度 + 進程名，有顏色區分
- 無參數或無效參數時顯示用戶指南

## Capabilities

### New Capabilities

- `port-finding`: 通過端口號查找使用該端口嘅進程
- `process-finding`: 通過關鍵字搜索進程名
- `process-killing`: 殺死找到嘅進程，支持確認提示同自動批准
- `cli-interface`: CLI 參數解析、輸出格式化、錯誤處理

### Modified Capabilities

<!-- 呢個係全新項目，冇現有能力需要修改 -->

## Impact

- **代碼**：全新 Rust 項目，使用模組化架構
- **依賴**：clap（參數解析）、dialoguer（交互確認）、colored（顏色輸出）
- **系統命令**：調用 `lsof` 查端口、`ps` 搵進程信息
- **平台**：支持 macOS 同 Linux
- **文檔**：README.md（英文）+ README-HK.md（粵語）
