already_registered = 您已經註冊過，您的使用者名稱是：{$username}
invalid_input = 無效的使用者名稱。使用者名稱不可為空，且只能包含英文字母、數字、底線（_）、中括號（[]）、連字號（-）與句點（.）。長度必須介於 3 到 20 個字元之間。
invalid_password_input = 無效的密碼，密碼不得為空白，且只能包含英文字母、數字。最少要4個字元最多為20個字元。
user_id_taken = 此使用者名稱已被註冊。
server_error = 伺服器發生異常，請洽管理員。
register_success = 註冊成功！使用者名稱：{$username}，密碼：{$password}。您可以輸入/chpass 新密碼來替換您的密碼。
not_registered = 您尚未註冊，請輸入/register來註冊帳號。
password_reset = 您的使用者名稱：{$username}，已完成重置密碼。您的新密碼為：{$password}。
report_invalid_input = 您的檢舉資料不完整。請選擇對戰與被檢舉玩家、檢舉分類，並詳細描述發生經過（至少 10 個字）。
report_success = 您的檢舉（#{$id}）已送出，請等待管理員處理。檢舉者的身分不會公開，詳細描述也只有管理員看得到。
report_invalid_screenshot = 截圖只接受 png、jpg、jpeg、gif、webp 格式，且檔案不能超過 8 MB。
report_unavailable = 檢舉系統目前無法使用，請通知管理員。
report_match_not_found = 找不到這場對戰，請從選單中選擇。只能檢舉進行中或 12 小時內結束的對戰。
report_player_not_in_match = 這名玩家不在您選的對戰中，請從選單中選擇玩家。
report_not_found = 查無此檢舉編號。
report_detail =
    檢舉 #{$id}
    檢舉者：<@{$reporter_id}>（{$reporter_name}，ID：{$reporter_id}）
    被檢舉玩家：{$reported}
    對戰：{$match}
    該場玩家：{$players}
    分類：{$reason}
    時間：{$time}
    詳細描述：{$comment}
report_reason_game_leaving = 遊戲中離
report_reason_misconduct = 惡意行為
report_reason_other = 其他
report_match_running = 進行中，{$minutes} 分鐘前開始
report_match_ended = 已結束，{$minutes} 分鐘前結束
no_permission = 您沒有使用此指令的權限。
admin_register_success = 帳號建立成功。使用者名稱：{$username}，密碼：{$password}。請將此資訊提供給玩家。
admin_register_log_failed = 帳號建立成功。使用者名稱：{$username}，密碼：{$password}。注意：稽核紀錄寫入失敗，請通知伺服器管理員。
admin_find_account_found = <@{$discord_id}> 註冊的帳號是：{$username}
admin_find_account_not_found = 查無資料。該玩家尚未註冊，或這個帳號是管理員建立的，因此沒有綁定任何 Discord 使用者。
admin_find_account_invalid_input = 請只填寫 user 或 username 其中一個。
