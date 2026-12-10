# ADR-0002：Agent 候選偵測

R01–R04：六種 Agent 的唯讀候選路徑、App bundle、系統根、Plugin、備份及 Kiro powers 分類。候選不代表安裝確認或實際載入。

R05：Codex 專案路徑向上搜尋至最近的 .git 邊界；沒有 Git 邊界時只保留明確指定目錄。App bundle 僅解析不超過 1 MiB 的簡單 XML 版本欄位，不執行 Agent、不解析外部實體；二進位 plist、無法辨識欄位及 CLI 版本仍為未知。版本來源隨結果保留，不能將 App 版本當成 CLI 版本。這是保守候選解析，不是完整 plist parser。

尚待：CLI 專案參數、手動路徑、JSON、Windows 執行檔、完整 plist 解析、真實 macOS 驗證。不得宣稱完整 F01 驗收。
