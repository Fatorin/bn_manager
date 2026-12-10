already_registered = You have already registered. Your username is: {$username}
invalid_input = Invalid username. Username cannot be blank and can only contain English letters, numbers, underscores (_), square brackets ([]), hyphens (-), and periods (.). It must be between 3 and 20 characters long.
invalid_password_input = Invalid password. The password cannot be blank and may only contain letters and numbers. It must be between 4 and 20 characters long.
user_id_taken = This username is already registered.
server_error = Server error. Please contact an administrator.
register_success = Registration successful! Username: {$username}, Password: {$password}. You can type /chpass new_password to change your password.
not_registered = You are not registered yet. Please enter /register to create an account.
password_reset = Your username: {$username}, password has been reset. Your new password is: {$password}.
report_invalid_input = Your report is incomplete. Pick the match and the player, choose a category, and describe in detail what happened (at least 10 characters).
report_success = Your report (#{$id}) has been submitted. Please wait for an administrator. Your identity is not shown publicly, and only administrators can read your description.
report_invalid_screenshot = Screenshots must be png, jpg, jpeg, gif or webp, and no larger than 4 MB.
report_unavailable = The report system is unavailable right now. Please let an administrator know.
report_match_not_found = That match was not found. Please pick it from the list; only games in progress or finished within the last 12 hours can be reported.
report_player_not_in_match = That player was not in the match you picked. Please pick the player from the list.
report_not_found = No report has that number.
report_detail =
    Report #{$id}
    Reporter: <@{$reporter_id}> ({$reporter_name}, ID: {$reporter_id})
    Reported player: {$reported}
    Match: {$match}
    Players: {$players}
    Category: {$reason}
    Time: {$time}
    Description: {$comment}
report_reason_game_leaving = Game Leaving
report_reason_misconduct = Misconduct
report_reason_other = Other
report_match_running = in progress, started {$minutes} min ago
report_match_ended = finished {$minutes} min ago
no_permission = You do not have permission to use this command.
admin_register_success = Account created. Username: {$username}, Password: {$password}. Please pass these credentials to the player.
admin_register_log_failed = Account created. Username: {$username}, Password: {$password}. Warning: the audit record could not be saved, please notify the server administrator.
admin_find_account_found = <@{$discord_id}> is registered as: {$username}
admin_find_account_not_found = No match. Either that player has not registered, or the account was created by an admin and is therefore not linked to any Discord user.
admin_find_account_invalid_input = Please fill in exactly one of user or username.
