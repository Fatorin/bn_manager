already_registered = 이미 등록되어 있습니다. 사용자 이름은 다음과 같습니다: {$username}
invalid_input = 잘못된 사용자 이름입니다. 사용자 이름은 비워둘 수 없으며, 영문자, 숫자, 밑줄(_), 대괄호([]), 하이픈(-), 마침표(.)만 사용할 수 있습니다. 길이는 3자에서 20자 사이여야 합니다.
invalid_password_input = 유효하지 않은 비밀번호입니다. 비밀번호는 비워둘 수 없으며, 영문자와 숫자만 포함할 수 있습니다. 최소 4자에서 최대 20자까지 가능합니다.
user_id_taken = 이 사용자 이름은 이미 등록되어 있습니다.
server_error = 서버 오류가 발생했습니다. 관리자에게 문의하세요.
register_success = 등록 성공! 사용자 이름: {$username}, 비밀번호: {$password}. /chpass 새 비밀번호를 입력하여 비밀번호를 변경할 수 있습니다.
not_registered = 아직 등록되지 않았습니다. /register 를 입력하여 계정을 등록하세요.
password_reset = 사용자 이름: {$username}, 비밀번호가 재설정되었습니다. 새 비밀번호는 다음과 같습니다: {$password}.
report_invalid_input = 신고 정보가 완전하지 않습니다. 경기와 플레이어를 선택하고, 신고 분류를 고른 뒤 발생한 상황을 자세히 설명해 주세요 (최소 10자).
report_success = 신고(#{$id})가 접수되었습니다. 관리자의 처리를 기다려 주세요. 신고자의 신원은 공개되지 않으며, 상세 설명은 관리자만 볼 수 있습니다.
report_invalid_screenshot = 스크린샷은 png, jpg, jpeg, gif, webp 형식만 가능하며 4 MB를 넘을 수 없습니다.
report_unavailable = 신고 시스템을 현재 사용할 수 없습니다. 관리자에게 알려 주세요.
report_match_not_found = 해당 경기를 찾을 수 없습니다. 목록에서 선택해 주세요. 진행 중이거나 12시간 이내에 끝난 경기만 신고할 수 있습니다.
report_player_not_in_match = 해당 플레이어는 선택한 경기에 없습니다. 목록에서 플레이어를 선택해 주세요.
report_not_found = 해당 신고 번호를 찾을 수 없습니다.
report_detail =
    신고 #{$id}
    신고자: <@{$reporter_id}> ({$reporter_name}, ID: {$reporter_id})
    신고된 플레이어: {$reported}
    경기: {$match}
    플레이어: {$players}
    분류: {$reason}
    시간: {$time}
    상세 설명: {$comment}
report_reason_game_leaving = 게임 이탈
report_reason_misconduct = 부정행위
report_reason_other = 기타
report_match_running = 진행 중, {$minutes}분 전 시작
report_match_ended = {$minutes}분 전 종료
no_permission = 이 명령어를 사용할 권한이 없습니다.
admin_register_success = 계정이 생성되었습니다. 사용자 이름: {$username}, 비밀번호: {$password}. 이 정보를 플레이어에게 전달해 주세요.
admin_register_log_failed = 계정이 생성되었습니다. 사용자 이름: {$username}, 비밀번호: {$password}. 주의: 감사 기록 저장에 실패했습니다. 서버 관리자에게 알려 주세요.
admin_find_account_found = <@{$discord_id}> 님이 등록한 계정: {$username}
admin_find_account_not_found = 결과가 없습니다. 해당 플레이어가 아직 등록하지 않았거나, 관리자가 생성한 계정이라 디스코드 사용자와 연결되어 있지 않습니다.
admin_find_account_invalid_input = user 또는 username 중 하나만 입력해 주세요.
