use crate::bot::commands::REPORT_COMMENT_MIN_CHARS;
use crate::bot::interactions::{command_send_message, is_admin};
use crate::bot::query::{
    create_report, delete_report, get_report, set_report_message_id, NewReport,
};
use crate::bot::response_code::ResponseCode;
use crate::i18n::I18N;
use crate::model::report::Report;
use crate::settings::CONFIG;
use crate::worker::recent_games::{find_recent_game, recent_games, unix_now, RecentGame};
use serenity::all::{
    Attachment, ButtonStyle, ChannelId, CommandDataOptionValue, CommandInteraction,
    ComponentInteraction, Context, CreateActionRow, CreateAttachment, CreateAutocompleteResponse,
    CreateButton, CreateEmbed, CreateInteractionResponse, CreateInteractionResponseMessage,
    CreateMessage, EditInteractionResponse, Timestamp,
};
use serenity::Error;
use sqlx::SqlitePool;
use std::time::Duration;
use tokio::time::timeout;
use tracing::{error, info, warn};

/// Prefix of the custom id on the "details" button under each report; the report id follows it.
pub const REPORT_DETAIL_BUTTON_PREFIX: &str = "report_detail:";

const SCREENSHOT_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];
/// Each screenshot is downloaded and uploaded again, so keep it small; a full-screen PNG still fits.
const SCREENSHOT_MAX_BYTES: u32 = 4 * 1024 * 1024;
const SCREENSHOT_DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(20);
/// Marks a "match" value as a picked suggestion, so a typed number such as the "1" of
/// "#1" is never mistaken for one.
const GAME_CHOICE_PREFIX: &str = "game:";
/// Discord shows at most 25 suggestions, each named in at most 100 characters.
const AUTOCOMPLETE_MAX_CHOICES: usize = 25;
const AUTOCOMPLETE_MAX_NAME_CHARS: usize = 100;

/// Report categories: the value Discord sends, and the label shown in the public channel.
const REASONS: [(&str, &str); 3] = [
    ("game_leaving", "Game Leaving"),
    ("misconduct", "Misconduct"),
    ("other", "Other"),
];

fn reason_label(code: &str) -> &str {
    REASONS
        .iter()
        .find(|(value, _)| *value == code)
        .map_or(code, |(_, label)| label)
}

fn option_str<'a>(command: &'a CommandInteraction, name: &str) -> &'a str {
    command
        .data
        .options
        .iter()
        .find(|opt| opt.name == name)
        .and_then(|opt| opt.value.as_str())
        .map(str::trim)
        .unwrap_or_default()
}

fn option_i64(command: &CommandInteraction, name: &str) -> Option<i64> {
    command
        .data
        .options
        .iter()
        .find(|opt| opt.name == name)
        .and_then(|opt| opt.value.as_i64())
}

/// The lower-cased extension of an accepted screenshot, or None for anything else.
fn screenshot_extension(attachment: &Attachment) -> Option<String> {
    let extension = attachment.filename.rsplit_once('.')?.1.to_lowercase();
    SCREENSHOT_EXTENSIONS
        .contains(&extension.as_str())
        .then_some(extension)
}

/// The game behind a "match" value: normally the id of a suggestion the player picked,
/// but a typed room name is accepted too while it names exactly one recent game. Room
/// names repeat once a bot restarts its "#N" counter, so an ambiguous name is refused.
fn resolve_game(value: &str, games: &[RecentGame]) -> Option<RecentGame> {
    if let Some(id) = value.strip_prefix(GAME_CHOICE_PREFIX) {
        return id.parse::<i64>().ok().and_then(find_recent_game);
    }

    let mut named = games
        .iter()
        .filter(|game| game.name.eq_ignore_ascii_case(value));
    match (named.next(), named.next()) {
        (Some(game), None) => Some(game.clone()),
        _ => None,
    }
}

/// Checks the game and player a report names against the games the bots ran, and
/// returns the game with the player's name as the game recorded it.
fn resolve_report_target(
    match_value: &str,
    username: &str,
) -> Result<(RecentGame, String), ResponseCode> {
    if CONFIG.bot_status_urls.is_empty() {
        // Reports are checked against the bots' games, so with no bot to ask the
        // setup is broken; refuse rather than take reports nobody can verify.
        error!("report refused: bot_status_urls is empty, so there are no games to report");
        return Err(ResponseCode::ReportUnavailable);
    }

    let game =
        resolve_game(match_value, &recent_games()).ok_or(ResponseCode::ReportMatchNotFound)?;
    let player = game
        .find_player(username)
        .ok_or(ResponseCode::ReportPlayerNotInMatch)?
        .to_string();

    Ok((game, player))
}

fn match_label(game: &RecentGame, now: i64, locale: &str, show_bot: bool) -> String {
    let (key, elapsed) = if game.is_running(now) {
        ("report_match_running", game.since_start(now))
    } else {
        ("report_match_ended", game.since_end(now))
    };
    let minutes = (elapsed / 60).to_string();
    let status = I18N.get_with_arg(key, locale, "minutes", &minutes);

    let label = if show_bot {
        format!("{} · {} · {}", game.name, status, game.bot)
    } else {
        format!("{} · {}", game.name, status)
    };
    label.chars().take(AUTOCOMPLETE_MAX_NAME_CHARS).collect()
}

/// Suggests recent games for "match", and that game's players for "username".
pub async fn handle_report_autocomplete(
    ctx: &Context,
    command: &CommandInteraction,
) -> serenity::Result<(), Error> {
    let Some(focused) = command.data.autocomplete() else {
        return Ok(());
    };
    let typed = focused.value.trim().to_lowercase();
    let locale = command.locale.as_str();
    let now = unix_now();
    let games = recent_games();

    let mut response = CreateAutocompleteResponse::new();
    match focused.name {
        "match" => {
            let show_bot = CONFIG.bot_status_urls.len() > 1;
            for game in games
                .iter()
                .filter(|game| game.name.to_lowercase().contains(&typed))
                .take(AUTOCOMPLETE_MAX_CHOICES)
            {
                response = response.add_string_choice(
                    match_label(game, now, locale, show_bot),
                    format!("{}{}", GAME_CHOICE_PREFIX, game.id),
                );
            }
        }
        "username" => {
            if let Some(game) = resolve_game(option_str(command, "match"), &games) {
                for player in game
                    .players
                    .iter()
                    .filter(|player| player.to_lowercase().contains(&typed))
                    .take(AUTOCOMPLETE_MAX_CHOICES)
                {
                    response = response.add_string_choice(player, player);
                }
            }
        }
        _ => {}
    }

    command
        .create_response(&ctx.http, CreateInteractionResponse::Autocomplete(response))
        .await
}

pub async fn handle_report(
    db: &SqlitePool,
    ctx: &Context,
    command: &CommandInteraction,
) -> serenity::Result<(), Error> {
    let locale = command.locale.as_str();

    let match_value = option_str(command, "match");
    let username = option_str(command, "username");
    let reason_code = option_str(command, "reason");
    let comment = option_str(command, "comment");

    let screenshot = command
        .data
        .options
        .iter()
        .find(|opt| opt.name == "screenshot")
        .and_then(|opt| match &opt.value {
            CommandDataOptionValue::Attachment(id) => command.data.resolved.attachments.get(id),
            _ => None,
        });

    // Discord enforces these limits in its client, but a request can still bypass it.
    let is_known_reason = REASONS.iter().any(|(value, _)| *value == reason_code);
    let comment_long_enough = comment.chars().count() >= REPORT_COMMENT_MIN_CHARS as usize;
    if match_value.is_empty() || username.is_empty() || !is_known_reason || !comment_long_enough {
        let message = I18N.get(ResponseCode::ReportInvalidInput.to_i18n_key(), locale);
        return command_send_message(ctx, command, message).await;
    }

    let (game, reported_username) = match resolve_report_target(match_value, username) {
        Ok(target) => target,
        Err(code) => {
            return command_send_message(ctx, command, I18N.get(code.to_i18n_key(), locale)).await
        }
    };

    let screenshot = match screenshot {
        None => None,
        Some(attachment) => match screenshot_extension(attachment) {
            Some(extension) if attachment.size <= SCREENSHOT_MAX_BYTES => {
                Some((attachment, extension))
            }
            _ => {
                let message = I18N.get(ResponseCode::ReportInvalidScreenshot.to_i18n_key(), locale);
                return command_send_message(ctx, command, message).await;
            }
        },
    };

    // Downloading the screenshot can outlast Discord's 3 second window.
    command.defer_ephemeral(&ctx.http).await?;

    let reply = match submit_report(
        db,
        ctx,
        command,
        &game,
        &reported_username,
        reason_code,
        comment,
        screenshot,
    )
    .await
    {
        Ok(report_id) => I18N.get_with_arg(
            ResponseCode::ReportSuccess.to_i18n_key(),
            locale,
            "id",
            &report_id.to_string(),
        ),
        Err(code) => I18N.get(code.to_i18n_key(), locale),
    };

    command
        .edit_response(&ctx.http, EditInteractionResponse::new().content(reply))
        .await?;

    Ok(())
}

/// Stores and posts a report, returning its id.
async fn submit_report(
    db: &SqlitePool,
    ctx: &Context,
    command: &CommandInteraction,
    game: &RecentGame,
    reported_username: &str,
    reason_code: &str,
    comment: &str,
    screenshot: Option<(&Attachment, String)>,
) -> Result<i64, ResponseCode> {
    // Re-uploading the file puts it on the channel message itself, where it shows inline
    // and stays available, and drops the original file name, which could name the reporter.
    let screenshot = match screenshot {
        None => None,
        Some((attachment, extension)) => {
            match timeout(SCREENSHOT_DOWNLOAD_TIMEOUT, attachment.download()).await {
                Ok(Ok(bytes)) if !bytes.is_empty() => Some((bytes, extension)),
                Ok(Ok(_)) => {
                    warn!("report screenshot download returned no data");
                    return Err(ResponseCode::ServerError);
                }
                Ok(Err(err)) => {
                    error!("report screenshot download failed, ex:{}", err);
                    return Err(ResponseCode::ServerError);
                }
                Err(_) => {
                    error!("report screenshot download timed out");
                    return Err(ResponseCode::ServerError);
                }
            }
        }
    };

    let reporter_discord_id = command.user.id.to_string();
    let game_players = game.players.join("\n");
    let new_report = NewReport {
        reporter_discord_id: &reporter_discord_id,
        reporter_username: &command.user.name,
        reported_username,
        game_name: &game.name,
        game_bot: &game.bot,
        game_started_at: game.started_at,
        game_players: &game_players,
        reason: reason_code,
        comment,
    };

    let report_id = create_report(db, &new_report).await.map_err(|err| {
        error!("create report failed, ex:{}", err);
        ResponseCode::ServerError
    })?;

    // Only the category and the evidence are public; who filed it and the
    // description stay behind the admin-only button.
    let mut embed = CreateEmbed::new()
        .title(format!("User Report #{}", report_id))
        .color(0xff0000)
        .field("Reported Player", reported_username, true)
        .field("Match", &game.name, true)
        .field("Reason", reason_label(reason_code), true)
        .timestamp(Timestamp::now());

    let mut message = CreateMessage::new();

    if let Some((bytes, extension)) = screenshot {
        let filename = format!("report_{}.{}", report_id, extension);
        embed = embed.image(format!("attachment://{}", filename));
        message = message.add_file(CreateAttachment::bytes(bytes, filename));
    }

    message = message.embed(embed);

    if CONFIG.has_admin_roles() {
        message = message.components(vec![CreateActionRow::Buttons(vec![CreateButton::new(
            format!("{}{}", REPORT_DETAIL_BUTTON_PREFIX, report_id),
        )
        .label("Details (admin only)")
        .style(ButtonStyle::Secondary)])]);
    }

    let channel = ChannelId::new(CONFIG.discord_report_channel_id);
    let posted = match channel.send_message(&ctx.http, message).await {
        Ok(posted) => posted,
        Err(err) => {
            error!(
                "post report to channel failed, ex:{}",
                super::handler::discord_error_summary(&err)
            );
            // Nobody would ever see a report that never reached the channel, so don't
            // keep it either; the player is told to try again.
            if let Err(err) = delete_report(db, report_id).await {
                error!("delete unposted report failed, ex:{}", err);
            }
            return Err(ResponseCode::ServerError);
        }
    };

    if let Err(err) = set_report_message_id(db, report_id, &posted.id.to_string()).await {
        // The report is already posted and its id is in the message, so this only loses
        // the link back to the message.
        warn!("save report message id failed, ex:{}", err);
    }

    Ok(report_id)
}

pub async fn handle_report_detail_button(
    db: &SqlitePool,
    ctx: &Context,
    component: &ComponentInteraction,
    report_id: &str,
) -> serenity::Result<(), Error> {
    let locale = component.locale.as_str();

    let message = if !is_admin(component.guild_id, component.member.as_ref()) {
        I18N.get(ResponseCode::NoPermission.to_i18n_key(), locale)
    } else {
        match report_id.parse::<i64>() {
            Ok(id) => {
                let admin_id = component.user.id.get();
                report_detail_message(db, id, locale, admin_id).await
            }
            Err(_) => I18N.get(ResponseCode::ReportNotFound.to_i18n_key(), locale),
        }
    };

    component
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .content(message)
                    .ephemeral(true),
            ),
        )
        .await
}

pub async fn handle_admin_find_report(
    db: &SqlitePool,
    ctx: &Context,
    command: &CommandInteraction,
) -> serenity::Result<(), Error> {
    let locale = command.locale.as_str();

    if !is_admin(command.guild_id, command.member.as_deref()) {
        let message = I18N.get(ResponseCode::NoPermission.to_i18n_key(), locale);
        return command_send_message(ctx, command, message).await;
    }

    let message = match option_i64(command, "report_id") {
        Some(id) => report_detail_message(db, id, locale, command.user.id.get()).await,
        None => I18N.get(ResponseCode::ReportNotFound.to_i18n_key(), locale),
    };

    command_send_message(ctx, command, message).await
}

async fn report_detail_message(db: &SqlitePool, id: i64, locale: &str, admin_id: u64) -> String {
    match get_report(db, id).await {
        Ok(Some(report)) => {
            // Revealing a reporter is the one thing this feature keeps from players, so
            // leave a trace of which admin looked.
            info!("admin {} viewed the reporter of report #{}", admin_id, id);
            format_report_detail(&report, locale)
        }
        Ok(None) => I18N.get(ResponseCode::ReportNotFound.to_i18n_key(), locale),
        Err(err) => {
            error!("get report failed, ex:{}", err);
            I18N.get(ResponseCode::ServerError.to_i18n_key(), locale)
        }
    }
}

fn format_report_detail(report: &Report, locale: &str) -> String {
    let reason = I18N.get(&format!("report_reason_{}", report.reason), locale);
    let args = vec![
        ("id", report.id.to_string()),
        ("reporter_id", report.reporter_discord_id.clone()),
        ("reporter_name", report.reporter_username.clone()),
        ("reported", report.reported_username.clone()),
        // Discord renders <t:...> in each viewer's own time zone.
        (
            "match",
            format!(
                "{} · {} · <t:{}:f>",
                report.game_name, report.game_bot, report.game_started_at
            ),
        ),
        ("players", report.game_players.replace('\n', ", ")),
        ("reason", reason),
        ("time", format!("<t:{}:f>", report.created_at)),
        ("comment", report.comment.clone()),
    ];
    let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();

    I18N.get_with_args(ResponseCode::ReportDetail.to_i18n_key(), locale, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_reasons_have_labels() {
        assert_eq!(reason_label("game_leaving"), "Game Leaving");
        assert_eq!(reason_label("other"), "Other");
        assert_eq!(reason_label("something_else"), "something_else");
    }

    #[test]
    fn a_typed_room_name_must_name_exactly_one_game() {
        let first = RecentGame::for_test(1, "Fate FTW(KR) #1", &["alice"]);
        let other = RecentGame::for_test(2, "Fate FTW(KR) #2", &["bob"]);
        let restarted = RecentGame::for_test(3, "Fate FTW(KR) #1", &["carol"]);

        let found = resolve_game("fate ftw(kr) #2", &[first.clone(), other.clone()]);
        assert_eq!(found.map(|game| game.id), Some(2));

        // After a bot restart two games share a name, so the name alone can't decide.
        assert!(resolve_game("Fate FTW(KR) #1", &[first.clone(), restarted]).is_none());

        // A bare number is a typed value, never an internal id.
        assert!(resolve_game("1", &[first, other]).is_none());
    }

    #[test]
    fn detail_names_the_reporter_on_separate_lines() {
        let report = Report {
            id: 7,
            reporter_discord_id: "123".to_string(),
            reporter_username: "alice".to_string(),
            reported_username: "bob".to_string(),
            game_name: "Fate FTW(KR) #1".to_string(),
            game_bot: "bot1".to_string(),
            game_started_at: 1_699_999_000,
            game_players: "alice\nbob".to_string(),
            reason: "misconduct".to_string(),
            comment: "kept feeding on purpose".to_string(),
            created_at: 1_700_000_000,
        };

        for locale in [
            crate::i18n::LANG_EN_US,
            crate::i18n::LANG_ZH_TW,
            crate::i18n::LANG_ZH_CN,
            crate::i18n::LANG_KO_KR,
        ] {
            let text = format_report_detail(&report, locale);
            assert!(text.contains("#7"), "{locale}: {text}");
            assert!(text.contains("<@123>"), "{locale}: {text}");
            assert!(text.contains("kept feeding on purpose"), "{locale}: {text}");
            assert!(text.contains("<t:1700000000:f>"), "{locale}: {text}");
            assert!(!text.contains("report_reason_"), "{locale}: {text}");
            assert!(
                text.contains("Fate FTW(KR) #1 · bot1 · <t:1699999000:f>"),
                "{locale}: {text}"
            );
            assert!(text.contains("alice, bob"), "{locale}: {text}");
            assert_eq!(text.lines().count(), 8, "{locale}: {text}");
        }
    }
}
