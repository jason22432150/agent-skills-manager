# ADR-0002：Agent 候選偵測

R01–R04：六種 Agent 的唯讀候選路徑、App bundle、系統根、Plugin、備份及 Kiro powers 分類。候選不代表安裝確認或實際載入。

R05：Codex 專案路徑向上搜尋至最近的 .git 邊界；沒有 Git 邊界時只保留明確指定目錄。App bundle 僅解析不超過 1 MiB 的簡單 XML 版本欄位，不執行 Agent、不解析外部實體；二進位 plist、無法辨識欄位及 CLI 版本仍為未知。版本來源隨結果保留，不能將 App 版本當成 CLI 版本。這是保守候選解析，不是完整 plist parser。

R06：CLI 支援絕對專案路徑、單次手動候選根及具 schema_version 的 JSON，使用 serde 序列化，不自行拼接 JSON。手動根不持久化，重複路徑不重複加入。

尚待：持久化手動路徑、Windows 執行檔、完整 plist 解析、真實 macOS 驗證。不得宣稱完整 F01 驗收。

R08：加入 GitHub 官方 macos-15 Runner 與 Ubuntu 並行測試；CI 先產生 lockfile，再以 --locked 執行 Clippy 與測試，並由 Ubuntu Job 輸出、保存 Cargo.lock 供下一修訂版納入版本控制。此為過渡流程，不代表跨執行可重現建置；鎖檔入庫後需移除 generate-lockfile 並加入相依安全稽核。尚未新增 plist 相依，先固定現有依賴。
