# ADR-0001: 唯讀邊界與狀態語意

- 狀態：已採用（P01-T01）
- 決策依據：[`skills-manager-plan.md`](../skills-manager-plan.md)

## 決策

第一階段由 Rust 共用核心提供領域模型、偵測與掃描；CLI 與日後的桌面 App 使用同一核心。先區分磁碟存在、已知搜尋路徑、Agent 原生清單可見及實際載入狀態，未知不得宣稱已啟用。

根目錄的 `Backup`、`Plugin`、`Builtin`、`Source` 類別不等於已啟用。來源時間無可查證紀錄則為未知，不從檔案時間推論。

P01-T01 只有型別與唯讀 CLI 骨架，**不掃描實際家目錄**。CLI 的 `agents` 只列出支援中的 adapter 名稱，並不代表安裝偵測成功。後續任何修改被掃描目錄的功能需另行規劃、取得同意。

## 驗收條件

- 核心模型能表示來源未知及載入待驗證。
- CLI 未實作的指令會失敗而非假裝成功。
- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --all-targets` 全數通過。
- CI 於對應 commit 完成後才標示驗證完成。
