use crate::i18n;
use crate::settings::CONFIG;
use serenity::all::*;

const COMMAND_REGISTER: &'static str = "register";
const COMMAND_FIND_ACCOUNT: &'static str = "find_account";
const COMMAND_LINK_ACCOUNT: &'static str = "link_account";
const COMMAND_CHANGE_PASSWORD: &'static str = "chpass";
const COMMAND_REPORT: &'static str = "report";
const COMMAND_ADMIN_REGISTER: &'static str = "admin_register";
const COMMAND_ADMIN_FIND_ACCOUNT: &'static str = "admin_find_account";
const COMMAND_ADMIN_FIND_REPORT: &'static str = "admin_find_report";

/// Shortest description a report may carry; admins can't act on a one-word report.
pub const REPORT_COMMENT_MIN_CHARS: u16 = 10;
pub const REPORT_COMMENT_MAX_CHARS: u16 = 1000;

#[derive(Debug, PartialEq, Eq)]
pub enum CommandType {
    Register,
    FindAccount,
    ChangePassword,
    Report,
    AdminRegister,
    AdminFindAccount,
    AdminFindReport,
}

impl CommandType {
    pub fn as_str(&self) -> &'static str {
        match self {
            CommandType::Register => COMMAND_REGISTER,
            CommandType::FindAccount => COMMAND_FIND_ACCOUNT,
            CommandType::ChangePassword => COMMAND_CHANGE_PASSWORD,
            CommandType::Report => COMMAND_REPORT,
            CommandType::AdminRegister => COMMAND_ADMIN_REGISTER,
            CommandType::AdminFindAccount => COMMAND_ADMIN_FIND_ACCOUNT,
            CommandType::AdminFindReport => COMMAND_ADMIN_FIND_REPORT,
        }
    }
}

impl From<CommandType> for String {
    fn from(cmd: CommandType) -> Self {
        cmd.as_str().to_string()
    }
}

impl std::str::FromStr for CommandType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            COMMAND_REGISTER => Ok(CommandType::Register),
            COMMAND_FIND_ACCOUNT => Ok(CommandType::FindAccount),
            COMMAND_CHANGE_PASSWORD => Ok(CommandType::ChangePassword),
            COMMAND_REPORT => Ok(CommandType::Report),
            COMMAND_ADMIN_REGISTER => Ok(CommandType::AdminRegister),
            COMMAND_ADMIN_FIND_ACCOUNT => Ok(CommandType::AdminFindAccount),
            COMMAND_ADMIN_FIND_REPORT => Ok(CommandType::AdminFindReport),
            _ => Err("unknown command".to_string()),
        }
    }
}

pub fn get_commands() -> Vec<CreateCommand> {
    let mut commands = vec![register(), find_account(), change_password(), report()];

    // The admin commands are only published when at least one admin role is configured.
    if CONFIG.has_admin_roles() {
        commands.push(admin_register());
        commands.push(admin_find_account());
        commands.push(admin_find_report());
    }

    commands
}

fn register() -> CreateCommand {
    CreateCommand::new(CommandType::Register)
        .description("Register Account")
        .description_localized(i18n::LANG_ZH_TW, "註冊新帳號")
        .description_localized(i18n::LANG_ZH_CN, "注册新账号")
        .description_localized(i18n::LANG_KO_KR, "새 계정을 등록하다")
        .add_option(
            CreateCommandOption::new(CommandOptionType::String, "username", "UserName")
                .description_localized(i18n::LANG_ZH_TW, "使用者名稱")
                .description_localized(i18n::LANG_ZH_CN, "用戶名")
                .description_localized(i18n::LANG_KO_KR, "사용자 이름")
                .required(true),
        )
}

fn find_account() -> CreateCommand {
    CreateCommand::new(CommandType::FindAccount)
        .description("Find your account")
        .description_localized(i18n::LANG_ZH_TW, "尋找帳號")
        .description_localized(i18n::LANG_ZH_CN, "寻找帐号")
        .description_localized(i18n::LANG_KO_KR, "계정 찾기")
}

fn change_password() -> CreateCommand {
    CreateCommand::new(CommandType::ChangePassword)
        .description("Change password")
        .description_localized(i18n::LANG_ZH_TW, "變更密碼")
        .description_localized(i18n::LANG_ZH_CN, "变更密码")
        .description_localized(i18n::LANG_KO_KR, "비밀번호 변경")
        .add_option(
            CreateCommandOption::new(CommandOptionType::String, "password", "Password")
                .description_localized(i18n::LANG_ZH_TW, "密碼")
                .description_localized(i18n::LANG_ZH_CN, "密码")
                .description_localized(i18n::LANG_KO_KR, "비밀번호")
                .required(true),
        )
}

fn report() -> CreateCommand {
    // Discord requires every required option to come before the optional ones.
    CreateCommand::new(CommandType::Report)
        .description("Report a player (your identity is not shown publicly)")
        .description_localized(i18n::LANG_ZH_TW, "檢舉玩家（檢舉者身分不會公開）")
        .description_localized(i18n::LANG_ZH_CN, "举报玩家（举报者身份不会公开）")
        .description_localized(
            i18n::LANG_KO_KR,
            "플레이어 신고 (신고자 신원은 공개되지 않음)",
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "match",
                "The game, e.g. \"Fate FTW(KR) #1\": pick it from the list",
            )
            .description_localized(
                i18n::LANG_ZH_TW,
                "對戰房間，例如「Fate FTW(KR) #1」，請從選單選擇",
            )
            .description_localized(
                i18n::LANG_ZH_CN,
                "对战房间，例如「Fate FTW(KR) #1」，请从选单选择",
            )
            .description_localized(
                i18n::LANG_KO_KR,
                "경기 방 (예: \"Fate FTW(KR) #1\"), 목록에서 선택",
            )
            .set_autocomplete(true)
            .max_length(100)
            .required(true),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "username",
                "Player you are reporting: pick from that game's players",
            )
            .description_localized(i18n::LANG_ZH_TW, "被檢舉玩家，請從該場玩家中選擇")
            .description_localized(i18n::LANG_ZH_CN, "被举报玩家，请从该场玩家中选择")
            .description_localized(
                i18n::LANG_KO_KR,
                "신고할 플레이어, 해당 경기의 플레이어 중에서 선택",
            )
            .set_autocomplete(true)
            .max_length(32)
            .required(true),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "reason",
                "Category (shown publicly)",
            )
            .description_localized(i18n::LANG_ZH_TW, "檢舉分類（會公開顯示）")
            .description_localized(i18n::LANG_ZH_CN, "举报分类（会公开显示）")
            .description_localized(i18n::LANG_KO_KR, "신고 분류 (공개됨)")
            .required(true)
            .add_string_choice_localized(
                "Game Leaving",
                "game_leaving",
                [
                    (i18n::LANG_ZH_TW, "遊戲中離"),
                    (i18n::LANG_ZH_CN, "游戏中离"),
                    (i18n::LANG_KO_KR, "게임 이탈"),
                ],
            )
            .add_string_choice_localized(
                "Misconduct",
                "misconduct",
                [
                    (i18n::LANG_ZH_TW, "惡意行為"),
                    (i18n::LANG_ZH_CN, "恶意行为"),
                    (i18n::LANG_KO_KR, "부정행위"),
                ],
            )
            .add_string_choice_localized(
                "Other",
                "other",
                [
                    (i18n::LANG_ZH_TW, "其他"),
                    (i18n::LANG_ZH_CN, "其他"),
                    (i18n::LANG_KO_KR, "기타"),
                ],
            ),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "comment",
                "Describe in detail what happened (only admins can see this)",
            )
            .description_localized(i18n::LANG_ZH_TW, "詳細描述發生經過（僅管理員可見）")
            .description_localized(i18n::LANG_ZH_CN, "详细描述发生经过（仅管理员可见）")
            .description_localized(
                i18n::LANG_KO_KR,
                "발생한 상황을 자세히 설명 (관리자만 볼 수 있음)",
            )
            .min_length(REPORT_COMMENT_MIN_CHARS)
            .max_length(REPORT_COMMENT_MAX_CHARS)
            .required(true),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::Attachment,
                "screenshot",
                "Screenshot (optional, shown publicly)",
            )
            .description_localized(i18n::LANG_ZH_TW, "截圖（選填，會公開顯示）")
            .description_localized(i18n::LANG_ZH_CN, "截图（选填，会公开显示）")
            .description_localized(i18n::LANG_KO_KR, "스크린샷 (선택 사항, 공개됨)")
            .required(false),
        )
}

fn admin_register() -> CreateCommand {
    CreateCommand::new(CommandType::AdminRegister)
        .description("[Admin] Create an account with a random password")
        .description_localized(i18n::LANG_ZH_TW, "[管理員] 建立帳號並產生隨機密碼")
        .description_localized(i18n::LANG_ZH_CN, "[管理员] 建立账号并产生随机密码")
        .description_localized(
            i18n::LANG_KO_KR,
            "[관리자] 계정을 생성하고 임의의 비밀번호를 발급",
        )
        .dm_permission(false)
        .add_option(
            CreateCommandOption::new(CommandOptionType::String, "username", "UserName")
                .description_localized(i18n::LANG_ZH_TW, "使用者名稱")
                .description_localized(i18n::LANG_ZH_CN, "用戶名")
                .description_localized(i18n::LANG_KO_KR, "사용자 이름")
                .required(true),
        )
}

fn admin_find_account() -> CreateCommand {
    CreateCommand::new(CommandType::AdminFindAccount)
        .description("[Admin] Look up a player's account by Discord user, or the other way round")
        .description_localized(i18n::LANG_ZH_TW, "[管理員] 用 Discord 使用者或帳號名稱互查")
        .description_localized(i18n::LANG_ZH_CN, "[管理员] 用 Discord 用户或账号名称互查")
        .description_localized(
            i18n::LANG_KO_KR,
            "[관리자] 디스코드 사용자 또는 계정 이름으로 조회",
        )
        .dm_permission(false)
        .add_option(
            CreateCommandOption::new(CommandOptionType::User, "user", "Discord user to look up")
                .description_localized(i18n::LANG_ZH_TW, "要查詢的 Discord 使用者")
                .description_localized(i18n::LANG_ZH_CN, "要查询的 Discord 用户")
                .description_localized(i18n::LANG_KO_KR, "조회할 디스코드 사용자")
                .required(false),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "username",
                "Account name to look up",
            )
            .description_localized(i18n::LANG_ZH_TW, "要查詢的帳號名稱")
            .description_localized(i18n::LANG_ZH_CN, "要查询的账号名称")
            .description_localized(i18n::LANG_KO_KR, "조회할 계정 이름")
            .required(false),
        )
}

fn admin_find_report() -> CreateCommand {
    CreateCommand::new(CommandType::AdminFindReport)
        .description("[Admin] Show who filed a report, and its full description")
        .description_localized(i18n::LANG_ZH_TW, "[管理員] 查詢檢舉者與檢舉的詳細內容")
        .description_localized(i18n::LANG_ZH_CN, "[管理员] 查询举报者与举报的详细内容")
        .description_localized(i18n::LANG_KO_KR, "[관리자] 신고자와 신고 상세 내용 조회")
        .dm_permission(false)
        .add_option(
            CreateCommandOption::new(CommandOptionType::Integer, "report_id", "Report number")
                .description_localized(i18n::LANG_ZH_TW, "檢舉編號")
                .description_localized(i18n::LANG_ZH_CN, "举报编号")
                .description_localized(i18n::LANG_KO_KR, "신고 번호")
                .min_int_value(1)
                .required(true),
        )
}
