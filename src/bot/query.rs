use crate::model::report::Report;
use crate::model::user::User;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

fn map_user(row: &SqliteRow) -> User {
    User {
        id: row.get("id"),
        discord_id: row.get("discord_id"),
        username: row.get("username"),
        created_at: row.get("created_at"),
    }
}

pub async fn get_user_by_discord_id(
    pool: &SqlitePool,
    discord_id: &str,
) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query("SELECT * FROM users WHERE discord_id = ?")
        .bind(discord_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.as_ref().map(map_user))
}

pub async fn get_user_by_username(
    pool: &SqlitePool,
    username: &str,
) -> Result<Option<User>, sqlx::Error> {
    // NOCASE matches how util::file::check_exist compares account file names, so a
    // lookup does not miss an account purely because of capitalisation.
    let row = sqlx::query("SELECT * FROM users WHERE username = ? COLLATE NOCASE")
        .bind(username)
        .fetch_optional(pool)
        .await?;

    Ok(row.as_ref().map(map_user))
}

pub async fn create_user(
    pool: &SqlitePool,
    discord_id: &str,
    username: &str,
) -> Result<User, sqlx::Error> {
    let row = sqlx::query("INSERT INTO users (discord_id, username) VALUES (?, ?) RETURNING *")
        .bind(discord_id)
        .bind(username)
        .fetch_one(pool)
        .await?;

    Ok(map_user(&row))
}

pub async fn create_admin_created_account(
    pool: &SqlitePool,
    username: &str,
    admin_discord_id: &str,
    admin_username: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO admin_created_accounts (username, admin_discord_id, admin_username) VALUES (?, ?, ?)",
    )
    .bind(username)
    .bind(admin_discord_id)
    .bind(admin_username)
    .execute(pool)
    .await?;

    Ok(())
}

fn map_report(row: &SqliteRow) -> Report {
    Report {
        id: row.get("id"),
        reporter_discord_id: row.get("reporter_discord_id"),
        reporter_username: row.get("reporter_username"),
        reported_username: row.get("reported_username"),
        game_name: row.get("game_name"),
        game_bot: row.get("game_bot"),
        game_started_at: row.get("game_started_at"),
        game_players: row.get("game_players"),
        reason: row.get("reason"),
        comment: row.get("comment"),
        created_at: row.get("created_at"),
    }
}

pub struct NewReport<'a> {
    pub reporter_discord_id: &'a str,
    pub reporter_username: &'a str,
    pub reported_username: &'a str,
    pub game_name: &'a str,
    pub game_bot: &'a str,
    pub game_started_at: i64,
    pub game_players: &'a str,
    pub reason: &'a str,
    pub comment: &'a str,
}

pub async fn create_report(pool: &SqlitePool, report: &NewReport<'_>) -> Result<i64, sqlx::Error> {
    let id = sqlx::query_scalar(
        "INSERT INTO reports (reporter_discord_id, reporter_username, reported_username, game_name, game_bot, game_started_at, game_players, reason, comment) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(report.reporter_discord_id)
    .bind(report.reporter_username)
    .bind(report.reported_username)
    .bind(report.game_name)
    .bind(report.game_bot)
    .bind(report.game_started_at)
    .bind(report.game_players)
    .bind(report.reason)
    .bind(report.comment)
    .fetch_one(pool)
    .await?;

    Ok(id)
}

pub async fn set_report_message_id(
    pool: &SqlitePool,
    id: i64,
    message_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE reports SET channel_message_id = ? WHERE id = ?")
        .bind(message_id)
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn delete_report(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM reports WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_report(pool: &SqlitePool, id: i64) -> Result<Option<Report>, sqlx::Error> {
    let row = sqlx::query("SELECT * FROM reports WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(row.as_ref().map(map_report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn report_round_trip() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();

        let id = create_report(
            &pool,
            &NewReport {
                reporter_discord_id: "123",
                reporter_username: "alice",
                reported_username: "bob",
                game_name: "Fate FTW(KR) #1",
                game_bot: "bot1",
                game_started_at: 1_700_000_000,
                game_players: "alice\nbob",
                reason: "other",
                comment: "kept feeding on purpose",
            },
        )
        .await
        .unwrap();

        set_report_message_id(&pool, id, "999").await.unwrap();

        let report = get_report(&pool, id).await.unwrap().unwrap();
        assert_eq!(report.id, id);
        assert_eq!(report.reporter_discord_id, "123");
        assert_eq!(report.reporter_username, "alice");
        assert_eq!(report.reported_username, "bob");
        assert_eq!(report.game_name, "Fate FTW(KR) #1");
        assert_eq!(report.game_bot, "bot1");
        assert_eq!(report.game_started_at, 1_700_000_000);
        assert_eq!(report.game_players, "alice\nbob");
        assert_eq!(report.reason, "other");
        assert_eq!(report.comment, "kept feeding on purpose");
        assert!(report.created_at > 0);

        delete_report(&pool, id).await.unwrap();
        assert!(get_report(&pool, id).await.unwrap().is_none());
    }
}
