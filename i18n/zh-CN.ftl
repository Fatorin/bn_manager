already_registered = 您已经注册过，您的用户名是：{$username}
invalid_input = 无效的用户名。用户名不能为空，只能包含英文字母、数字、下划线（_）、中括号（[]）、连字符（-）和句点（.）。长度必须在 3 到 20 个字符之间。
invalid_password_input = 無效的密碼，密碼不能為空，且只能包含英文字母和數字。最少4個字符，最多20個字符。
user_id_taken = 此用户名已被注册。
server_error = 服务器发生异常，请联系管理员。
register_success = 注册成功！用户名：{$username}，密码：{$password}。您可以输入/chpass 新密码来更换您的密码。
not_registered = 您尚未注册，请输入/register来注册账号。
password_reset = 您的用户名：{$username}，已完成重置密码。您的新密码为：{$password}。
report_invalid_input = 您的举报资料不完整。请选择对战与被举报玩家、举报分类，并详细描述发生经过（至少 10 个字）。
report_success = 您的举报（#{$id}）已提交，请等待管理员处理。举报者的身份不会公开，详细描述也只有管理员看得到。
report_invalid_screenshot = 截图只接受 png、jpg、jpeg、gif、webp 格式，且文件不能超过 8 MB。
report_unavailable = 举报系统目前无法使用，请通知管理员。
report_match_not_found = 找不到这场对战，请从选单中选择。只能举报进行中或 12 小时内结束的对战。
report_player_not_in_match = 这名玩家不在您选的对战中，请从选单中选择玩家。
report_not_found = 查无此举报编号。
report_detail =
    举报 #{$id}
    举报者：<@{$reporter_id}>（{$reporter_name}，ID：{$reporter_id}）
    被举报玩家：{$reported}
    对战：{$match}
    该场玩家：{$players}
    分类：{$reason}
    时间：{$time}
    详细描述：{$comment}
report_reason_game_leaving = 游戏中离
report_reason_misconduct = 恶意行为
report_reason_other = 其他
report_match_running = 进行中，{$minutes} 分钟前开始
report_match_ended = 已结束，{$minutes} 分钟前结束
no_permission = 您没有使用此指令的权限。
admin_register_success = 账号建立成功。用户名：{$username}，密码：{$password}。请将此信息提供给玩家。
admin_register_log_failed = 账号建立成功。用户名：{$username}，密码：{$password}。注意：审计记录写入失败，请通知服务器管理员。
admin_find_account_found = <@{$discord_id}> 注册的账号是：{$username}
admin_find_account_not_found = 查无数据。该玩家尚未注册，或这个账号是管理员建立的，因此没有绑定任何 Discord 用户。
admin_find_account_invalid_input = 请只填写 user 或 username 其中一个。
