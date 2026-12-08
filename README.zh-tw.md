# BN_MANAGER
[![en](https://img.shields.io/badge/Lang-English-red.svg)](https://github.com/fatorin/bn_manager/blob/master/README.md)
[![zh-tw](https://img.shields.io/badge/Lang-正體中文-blue.svg)](https://github.com/fatorin/bn_manager/blob/master/README.zh-tw.md)

BN_MANAGER 是一個專為 [PVPGN](https://github.com/pvpgn/pvpgn-server) 設計的管理工具，提供直觀的界面來監控和管理 Battle.net 遊戲環境。

## 功能概述

- **房間監控**：即時觀看正在運行的房間 — [ghostpp-rs](https://github.com/Fatorin/ghostpp-rs) 機器人的房間直接讀取各機器人的 `/status` 端點（`bot_status_urls`，含玩家名單與遊戲階段），其餘 PvPGN 房間另外列出並排除機器人房間
- **地圖管理**：特定玩家可通過隱藏頁面上傳自定義地圖
- **帳號整合**：
    - 通過 Discord 註冊並綁定 PvPGN 帳號
    - 安全修改帳號密碼
    - 玩家檢舉系統

### Discord 指令

玩家可以在 Discord 頻道使用以下指令：
- `/register` - 註冊新帳號
- `/find_account` - 尋找帳號
- `/forget_password` - 忘記密碼
- `/report` - 檢舉玩家。必填：對戰、被檢舉玩家、檢舉分類、詳細描述；截圖選填。
  對戰從選單選擇，列出 `bot_status_urls` 中各 bot 進行中或 12 小時內結束的對戰；玩家則從該場的玩家中選擇（包含中離的玩家）。對戰紀錄存在 `recent_games` 資料表，重新啟動後仍會保留。`/report` 必須設定 `bot_status_urls`，留空時所有檢舉都會被拒絕，並提示玩家通知管理員。
  檢舉會以匿名方式發到檢舉頻道：分類、玩家、對戰與截圖公開顯示，檢舉者與詳細描述只有管理員看得到。

持有 `discord_admin_role_ids` 所列任一身分組的管理員，另外可以使用：
- `/admin_register` - 建立帳號並產生隨機密碼（回覆僅管理員可見），同時會將建立者記錄到 `admin_created_accounts` 資料表。
- `/admin_find_account` - 用 Discord 使用者查帳號，或用帳號名稱反查 Discord 使用者，兩個參數擇一填寫。
  只查得到玩家自行 `/register` 的帳號；`/admin_register` 建立的帳號不綁定 Discord，因此查不到。
- `/admin_find_report` - 用檢舉編號查詢檢舉者與詳細描述。檢舉頻道中每則檢舉下方的「Details (admin only)」按鈕也能查看，結果只有按下的管理員看得到。
  `discord_admin_role_ids` 留空時不會註冊這些指令，也不會出現該按鈕。

## 使用說明

請依照 `settings.toml` 文件進行設定即可使用本工具。確保所有必要參數都已正確設定。

## 授權協議

BN_MANAGER 使用 MIT 授權。
