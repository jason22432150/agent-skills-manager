# ADR-0002：Agent 候選偵測

P01-T02-R01/R02：以明確 home、PATH、選用 project 參數建構六種 Agent 路徑。執行檔候選不代表安裝確認；不執行未知程式取得版本。測試不讀取真實家目錄。

P01-T02-R03：加入 macOS App bundle 候選（僅檢查 Info.plist 存在）、Codex 系統根、Cursor Plugin 候選、Antigravity Plugin 子目錄及備份候選、Kiro powers 非 skill 相關路徑。所有候選仍待驗證；不解析或執行 App。Plugin 路徑依規劃及候選命名，尚未以實際安裝驗證。系統與 App 位置可注入以隔離測試。

待補：版本來源解析、Codex 專案向上搜尋、手動路徑、JSON、Windows 執行檔及真實 macOS 驗證。不可宣稱完整 F01 驗收。
