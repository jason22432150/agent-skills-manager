# ADR-0002：Agent 候選偵測

R01–R04：六種 Agent 的唯讀候選路徑、App bundle、系統根、Plugin、備份及 Kiro powers 分類。候選不代表安裝確認或實際載入。

R05：Codex 專案路徑向上搜尋至最近的 .git 邊界；沒有 Git 邊界時只保留明確指定目錄。App bundle 僅解析不超過 1 MiB 的簡單 XML 版本欄位，不執行 Agent、不解析外部實體；二進位 plist、無法辨識欄位及 CLI 版本仍為未知。版本來源隨結果保留，不能將 App 版本當成 CLI 版本。這是保守候選解析，不是完整 plist parser。

R06：CLI 支援絕對專案路徑、單次手動候選根及具 schema_version 的 JSON，使用 serde 序列化，不自行拼接 JSON。手動根不持久化，重複路徑不重複加入。

尚待：持久化手動路徑、Windows 執行檔、完整 plist 解析、真實 macOS 驗證。不得宣稱完整 F01 驗收。

R08：加入 GitHub 官方 macos-15 Runner 與 Ubuntu 並行測試；CI 先產生 lockfile，再以 --locked 執行 Clippy 與測試，並由 Ubuntu Job 輸出、保存 Cargo.lock 供下一修訂版納入版本控制。此為過渡流程，不代表跨執行可重現建置；鎖檔入庫後需移除 generate-lockfile 並加入相依安全稽核。尚未新增 plist 相依，先固定現有依賴。

R09：Cargo.lock 取自 CI #17 與 #18 的 Ubuntu Job 原始輸出，逐字比對一致後入庫。取消每次重新解析版本，改用 cargo fetch/clippy/test --locked。新增獨立 RustSec cargo-audit Job，不忽略公告或允許失敗。稽核工具目前透過 cargo install --locked 安裝，工具版本本身尚未固定。此處固定相依圖，不宣稱位元級可重現建置。

R10：macOS 使用絕對路徑 /usr/bin/plutil 的 -extract raw -expect string -n --，安全地讀取 XML/Binary Info.plist 至 stdout，不經 shell、不執行任何 Agent、不使用 -convert 覆寫。讀取前保留 1 MiB 檔案大小限制、版本值最多 128 bytes 且字元白名單；讀取失敗標未知。macOS fixture 測試先於暫存目錄產生 binary plist 並比對原檔位元不變。非 macOS 保留受限 XML 偵測，binary 仍未知。使用系統工具會額外啟動唯讀子行程，並非純 Rust plist parser。

R11：加入 App-owned JSON 手動路徑登錄（schema_version=1），macOS Application Support、Linux XDG config、Windows APPDATA 作為設定候選位置；paths add 僅寫本程式目錄，agents 自動讀入並與單次 --root 合併。禁止相對路徑、父目錄跳轉、符號連結設定檔、未知 schema、超量檔案與壞掉的 JSON；以原子暫存檔取代，測試確保沒有觸碰 skill 目錄。持久化是本程式設定例外，不是修改 Agent 或 Skills；尚未提供多進程寫入鎖，Windows 檔案取代需實機驗證。
