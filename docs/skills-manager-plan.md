# Agent Skills Manager 規劃

## 已確認的方向

- 產品形態：桌面應用，並提供 CLI，讓人與 Agent 呼叫同一套操作。
- 第一階段範圍：唯讀盤點與檢視，包含 Agent 偵測、掃描、清冊搜尋、詳情、健康檢查。安裝、啟用、同步、去重等寫入操作放到後續階段。
- 介面語言預設繁體中文。第一階段以 macOS 為主，路徑模型保留跨平台空間。

需求的核心不是「把 skill 複製到各 Agent」，而是分清楚：磁碟上存在、設定上啟用、原生清單可見、實際功能已驗證。這四層狀態在第一階段就要建模，即使實際載入結果多數只能標成「待驗證」。

## 問題

這些現況會直接決定掃描器不能把「資料夾裡有 SKILL.md」當成「已啟用」。

- 共用來源目錄可能同時被多個 Agent 讀取，並混有符號連結與獨立目錄。
- 各 Agent 仍可能保留專屬 skill 目錄與內建 skill，不能只看官方使用者路徑。
- Cursor 會讀取自身目錄，也會相容讀取其他 Agent 的 skills 目錄，以及產品管理內建目錄與 Plugin 快取。
- 備份目錄必須標成備份，不能算啟用中。
- 部分 Agent 的設定存在，但 skills 目錄可能尚未建立；相容路徑仍可能讓 skill 被發現。
- 來源歷史應以 lock 檔等可查證紀錄為準；檔案修改時間不能拿來推算安裝日期。

## 產品結構

核心是一個本機函式庫。桌面介面與 CLI 都只呼叫它，避免兩套掃描規則。

```mermaid
flowchart LR
  Desktop[TauriDesktop] --> Core[asmCore]
  Cli[asmCLI] --> Core
  Core --> Detect[AgentDetect]
  Core --> Scan[SkillScan]
  Core --> Catalog[CatalogIndex]
  Core --> Health[HealthCheck]
  Detect --> Disk[LocalFilesystem]
  Scan --> Disk
  Catalog --> Store[AppSupportIndex]
```

建議技術選擇：

- 核心與 CLI：Rust。掃描、符號連結、權限、雜湊與路徑邊界都在這裡處理。
- 桌面殼：Tauri 2。檔案系統存取留在 Rust command，不把家目錄寫入權限交給前端。
- 介面：React + TypeScript。清冊需要密集表格、篩選、Markdown 預覽與資料夾開啟。
- 索引：SQLite，放在 Application Support。索引可重建，不是 skill 內容的唯一來源。
- Markdown 預覽只渲染，不執行 skill 內的腳本、指令或外部工具。

建議目錄：

- `crates/asm-core`：偵測、掃描、分類、索引、健康檢查
- `crates/asm-cli`：`asm` 命令列
- `apps/desktop`：Tauri 桌面應用
- `docs/adr`：記錄路徑模型、狀態模型與唯讀邊界

## 領域模型

第一階段就要把「同一個 skill」和「某一處安裝紀錄」分開。

- `Agent`：產品、介面種類（IDE / CLI）、版本、是否偵測到、支援狀態。
- `SkillRoot`：一個搜尋根目錄，含所屬 Agent、範圍（全域 / 專案 / 內建 / Plugin / 備份 / 來源庫 / 未知巢狀）、是否已確認。
- `SkillInstallation`：某個根目錄下的一筆安裝紀錄，含路徑、是否為符號連結、連結目標、是否失效、內容雜湊。
- `SkillIdentity`：依宣告名稱與內容分組。同名但內容不同要分開；內容相同但路徑不同要能看出是副本還是共用實體。
- `Provenance`：來源網址、Repository、版本、Commit、安裝時間、更新時間、檔案雜湊。查不到就顯示未知。
- `EffectiveStatus`：分開記錄磁碟存在、是否位於該 Agent 的搜尋路徑、是否為內建或 Plugin 快取、是否可能被相容路徑重複發現。實際載入無法確認時標成待驗證。

內容雜湊涵蓋 `SKILL.md`、附件相對路徑、檔案內容與基本權限。符號連結本身與解析後的目標都要記錄，避免把共用實體誤判成多份獨立內容。

## Agent 路徑登錄

路徑寫成可版本化的 adapter，不散落在 UI。未確認的路徑要顯示「未確認」，並允許使用者手動加入搜尋路徑。

- Codex：使用者層 `~/.agents/skills`；本機仍需掃描 `~/.codex/skills` 與 `~/.codex/skills/.system`。專案層從目前目錄向上到倉庫根的 `.agents/skills`。系統層 `/etc/codex/skills` 列為管理位置，預設唯讀。
- Claude Code：`~/.claude/skills`、專案 `.claude/skills`。`~/.claude/.agents/skills` 若存在，標成來源或未確認巢狀，不直接當成已啟用。
- Cursor IDE / CLI：`~/.cursor/skills`、`~/.agents/skills`、專案 `.cursor/skills` 與 `.agents/skills`，並相容掃描 `.claude/skills`、`.codex/skills`。`~/.cursor/skills-cursor` 標成產品管理內建。Plugin 快取標成 Plugin，預設只供查看。Cursor 會遞迴發現巢狀 `SKILL.md`，掃描器要跟著這個規則，但巢狀結果要標示發現方式。
- OpenCode：`~/.config/opencode/skills`、專案 `.opencode/skills`，並相容 `.claude/skills`、`.agents/skills` 及其使用者層對應路徑。
- Kiro IDE / CLI：`~/.kiro/skills`、專案 `.kiro/skills`。CLI 另讀 `.agents/skills` 與 `~/.agents/skills`。`~/.kiro/powers` 標成相關但非標準 skill 根，第一階段只盤點、不展開成可管理 skill。
- Antigravity App / IDE / CLI：全域 `~/.gemini/config/skills`，專案 `.agents/skills`，並辨識相容目錄 `.agent/skills`。CLI 另讀 `~/.gemini/antigravity-cli/skills`、`~/.gemini/skills`、`~/.gemini/config/plugins/*/skills`。內建與 `antigravity-backup` 分開標記。IDE 另接受舊路徑 `~/.gemini/antigravity/skills`。

手動新增的專案路徑只掃描使用者指定的專案，不掃描整個家目錄或未指定的專案目錄樹。

## 第一階段功能對應

- F01：偵測已安裝 Agent，顯示版本、設定位置、可管理來源與支援狀態。找不到執行檔但目錄存在時，標成「目錄存在、程式未確認」。
- F02：掃描全域、Agent 專屬與指定專案。辨識 `SKILL.md`、附件、腳本、符號連結與失效連結。
- F03：依名稱、描述、分類線索、來源、版本、Agent、專案與狀態篩選。同名項目、獨立內容與各處安裝紀錄分開顯示。可開啟所在資料夾。
- F04：讀取可查證的來源紀錄，例如 `.skill-lock.json`、Git remote、已知 lock 檔。無法查證就顯示未知。第一階段只記錄本機內容雜湊，並在有來源雜湊時標出是否與來源不同。
- F05：Markdown 預覽、目錄與附件清單、相對連結目標、frontmatter 中的工具與相容性欄位。只讀取。
- F17 的唯讀部分：同一 Agent 是否可能從不同搜尋位置看到同名 skill、失效連結、缺少主文件、名稱與資料夾不一致、frontmatter 不完整。
- F22 的唯讀摘要：各 Agent 數量、共用實體、獨立版本、重複候選、失效連結、待審查項目。匯出可先做 JSON，內容不含 skill 原文。

明確不做的事：不安裝、不移動、不改名、不建立連結、不寫入 Agent 目錄、不跟隨 skill 內指示執行任何程式。

## 介面

桌面應用第一階段包含五個畫面：

- 總覽：Agent 支援狀態與健康摘要。
- Agent：版本、搜尋根目錄、確認狀態、手動新增路徑。
- 清冊：篩選、搜尋、同名分組、安裝位置。
- 詳情：預覽、附件、來源、雜湊、被哪些 Agent 路徑看見。
- 健康檢查：重複發現、失效連結、缺少主文件、待驗證載入。

CLI 對應同一組唯讀命令，預設給人閱讀，加上 `--json` 給 Agent：

- `asm agents`
- `asm scan [--project PATH]`
- `asm list` 加上篩選參數
- `asm show <id>`
- `asm doctor`
- `asm paths add`

## 後續階段，先定邊界

第一階段的資料模型要能接到這些操作，但現在不實作寫入。

- 第二階段：匯入安裝、建立編輯複製、分類標籤、啟用停用封存。所有寫入先產生變更清單，衝突時不覆蓋。
- 第三階段：重複偵測、並排差異、共用母版、跨 Agent 部署。預設不假設所有 Agent 都能正確讀取符號連結。
- 第四階段：更新與回復、備份完整性、隔離區、中斷復原、敏感資訊檢查、報告匯出、操作歷史與設定匯出。

共用母版若之後建立，放在應用自己的資料目錄，不直接把 `~/.agents/skills` 改成唯一真相來源。該目錄目前已被 Codex、Cursor、Kiro 與 OpenCode 當成搜尋路徑。

## 驗證

- 核心單元測試使用暫存目錄，覆蓋符號連結、失效連結、同名不同內容、內建目錄、備份目錄、巢狀 `SKILL.md`。
- 掃描測試不得讀取或改寫真實家目錄；真實機器掃描只作為手動驗收。
- CLI 測試確認 `--json` 結構穩定，且命令過程沒有寫入被掃描路徑。
- 桌面應用完成後，用實際視窗檢查總覽、清冊、詳情與健康檢查。第一階段若還沒有可執行的桌面建置流程，至少先用 CLI 對 fixture 驗證行為。

## 實作順序

1. 建立 workspace、核心 crate、CLI 骨架與 fixture 專案。
2. 實作 Agent 偵測與路徑 adapter。
3. 實作掃描、分類、雜湊與索引。
4. 實作清冊查詢、詳情讀取與健康檢查。
5. 接上 Tauri 桌面介面與唯讀 CLI。
6. 用本機 fixture 與手動掃描確認分類結果符合上述現況。
