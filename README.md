# Agent Skills Manager

用來盤點、檢視不同 AI Agent Skills 的本機桌面應用與 CLI。

目前進入 **P01（唯讀盤點）**，已建立 Rust workspace、共用核心的領域模型及 CLI 骨架。**尚未實作掃描及桌面介面**；CLI 已能唯讀列出 Agent 設定目錄與 PATH 執行檔候選；版本及實際載入仍為未知，不執行 Agent 程式。

## 專案結構

- `crates/asm-core`：Rust 共用領域模型，後續承擔偵測及掃描。
- `crates/asm-cli`：`asm` CLI。
- `apps/desktop`：後續 Tauri 2 桌面程式（尚未建立）。
- `docs/adr`：架構決策。

## 開發（macOS / Linux / Windows）

前置：安裝 Rust stable 工具鏈（含 cargo、rustfmt、clippy），在本 Repository 根目錄執行：

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo run -p asm-cli -- --help
cargo run -p asm-cli -- agents
cargo run -p asm-cli -- agents --json
```

測試只使用隔離 fixture；agents 命令會讀取本機設定目錄及 PATH 的檔案 metadata，不會執行 Agent。輸出包含本機路徑，請勿公開貼上。上述編譯命令只讀取專案程式碼，編譯時會建立可重建的 `target/` 目錄，不會修改 Agent Skills；如需清除編譯結果可執行 `cargo clean`。

## CLI 參數

`agents --project PATH` 接受絕對專案路徑；`--root AGENT PATH` 可重複指定本次執行的手動候選根，亦須為絕對路徑。`--json` 輸出 schema_version 1 的 JSON。手動候選不會寫入設定、不會被視為已啟用。輸出含私人路徑，請勿提交至公開儲存庫。

## 文件

- [功能需求](docs/Agent-Skills-Manager-功能需求.docx)
- [第一階段規劃](docs/skills-manager-plan.md)
- [ADR-0001 唯讀邊界](docs/adr/0001-read-only-boundary.md)
