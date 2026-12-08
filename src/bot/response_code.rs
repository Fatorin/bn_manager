#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResponseCode {
    AlreadyRegistered,
    InvalidInput,
    InvalidPasswordInput,
    UserIdTaken(String),
    ServerError,
    RegisterSuccess,
    NotRegistered,
    PasswordReset,
    ReportInvalidInput,
    ReportSuccess,
    ReportInvalidScreenshot,
    ReportUnavailable,
    ReportMatchNotFound,
    ReportPlayerNotInMatch,
    ReportNotFound,
    ReportDetail,
    NoPermission,
    AdminRegisterSuccess,
    AdminRegisterLogFailed,
    AdminFindAccountFound,
    AdminFindAccountNotFound,
    AdminFindAccountInvalidInput,
}

impl ResponseCode {
    pub fn to_i18n_key(&self) -> &'static str {
        match self {
            ResponseCode::AlreadyRegistered => "already_registered",
            ResponseCode::InvalidInput => "invalid_input",
            ResponseCode::InvalidPasswordInput => "invalid_password_input",
            ResponseCode::UserIdTaken(_) => "user_id_taken",
            ResponseCode::ServerError => "server_error",
            ResponseCode::RegisterSuccess => "register_success",
            ResponseCode::NotRegistered => "not_registered",
            ResponseCode::PasswordReset => "password_reset",
            ResponseCode::ReportInvalidInput => "report_invalid_input",
            ResponseCode::ReportSuccess => "report_success",
            ResponseCode::ReportInvalidScreenshot => "report_invalid_screenshot",
            ResponseCode::ReportUnavailable => "report_unavailable",
            ResponseCode::ReportMatchNotFound => "report_match_not_found",
            ResponseCode::ReportPlayerNotInMatch => "report_player_not_in_match",
            ResponseCode::ReportNotFound => "report_not_found",
            ResponseCode::ReportDetail => "report_detail",
            ResponseCode::NoPermission => "no_permission",
            ResponseCode::AdminRegisterSuccess => "admin_register_success",
            ResponseCode::AdminRegisterLogFailed => "admin_register_log_failed",
            ResponseCode::AdminFindAccountFound => "admin_find_account_found",
            ResponseCode::AdminFindAccountNotFound => "admin_find_account_not_found",
            ResponseCode::AdminFindAccountInvalidInput => "admin_find_account_invalid_input",
        }
    }
}
