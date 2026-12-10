# ADR-0002：Agent 候選偵測

P01-T02-R01：以明確 home、PATH、選用 project 參數建構六種 Agent 路徑，僅讀取 metadata。執行檔候選不代表安裝確認；不執行未知程式取得版本。測試不讀取真實家目錄。

目前尚未涵蓋 macOS App bundle、版本、系統根目錄、Plugin 動態路徑、備份目錄、Codex 專案向上搜尋、手動路徑及 Kiro powers；Windows 執行檔判定未實作。後續補齊，不得將候選視為完整 F01 驗收。CLI 暫時只列全域候選；JSON 與專案參數尚未接入。
