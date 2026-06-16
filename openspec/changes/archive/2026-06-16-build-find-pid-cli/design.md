## Context

`find-pid` 係一個全新嘅 CLI 工具，用 Rust 編寫，目標係簡化查找同管理進程嘅工作流程。現有方案需要用戶手動組合 lsof、ps 等命令，效率唔高且容易出錯。

**當前狀態**：空项目，只有 README 同 .gitignore
**平台**：macOS + Linux
**依賴**：系統命令 lsof、ps

## Goals / Non-Goals

**Goals:**
- 提供簡單易用嘅 CLI 界面查找端口同進程
- 支持殺死進程前嘅確認提示
- 輸出清晰、有顏色區分
- 模組化架構，易維護易擴展
- 小巧快速，唔需要用戶額外安裝

**Non-Goals:**
- 唔支持 Windows
- 唔實現跨平台系統命令調用（直接用 lsof/ps）
- 唔添加日誌功能
- 唔發布到 crates.io

## Decisions

### 1. 參數解析：clap

**選擇**：使用 clap v4 with derive macros
**理由**：
- Rust 生態最流行嘅參數解析庫
- derive macros 減少樣板代碼
- 自動生成 help 信息
- **替代方案**：自己實現（增加維護成本）、structopt（已過時）

### 2. 系統命令調用：std::process::Command

**選擇**：直接調用系統命令 lsof + ps
**理由**：
- lsof 喺 macOS/Linux 都可用
- 實現簡單，唔需要額外依賴
- 效能足夠
- **替代方案**：用 Rust 庫（如 sysinfo）— 增加依賴，可能唔夠靈活

### 3. 交互確認：dialoguer

**選擇**：使用 dialoguer 庫
**理由**：
- 流行且維護良好
- 支持確認提示、選擇列表
- **替代方案**：inquire（類似功能，但 dialoguer 更流行）

### 4. 顏色輸出：colored

**選擇**：使用 colored 庫
**理由**：
- 簡單易用
- 跨平台支持
- **替代方案**：ansi_term（較舊）

### 5. 模組化架構

**選擇**：按功能拆分成獨立模組
**結構**：
```
src/
├── main.rs      # 入口，參數解析
├── cli.rs       # clap 參數定義
├── port.rs      # lsof 查端口
├── process.rs   # ps 搵進程
├── killer.rs    # 殺進程邏輯
├── output.rs    # 格式化輸出
└── error.rs     # 錯誤類型
```
**理由**：
- 職責分離，易測試
- 易維護同擴展
- 符合 Rust 社區最佳實踐

### 6. 輸出格式

**選擇**：pid 固定寬度 (8 chars) + 進程名，有顏色
**格式**：
```
   1234  node
   5678  python3
  12345  nginx
```
**理由**：
- 固定寬度易讀
- 顏色區分 pid 同 name

## Risks / Trade-offs

### 風險 1：系統命令輸出格式變動
- **風險**：lsof/ps 輸出格式可能隨版本變動
- **緩解**：寫集成測試，定期測試

### 風險 2：權限問題
- **風險**：殺死其他用戶嘅進程需要 root 權限
- **緩解**：顯示詳細錯誤信息，建議用戶用 sudo

### 風險 3：端口衝突
- **風險**：多個進程使用同一端口
- **緩解**：顯示所有匹配嘅進程，用戶自行決定

### Trade-offs
- **簡單 vs 靈活**：選擇簡單實現，唔支持複雜過濾
- **依賴 vs 功能**：保持最小依賴，犧牲一些高級功能
