//! Games the bots have run recently, kept so a player can be reported against the game
//! they were in. Built from the same `/status` polls as the room list, and saved to
//! SQLite so a restart of this service does not forget them.

use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

use once_cell::sync::Lazy;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};
use tracing::{info, warn};

use crate::model::room::BotGame;

/// How long after a game was last seen it can still be reported, in seconds.
pub const REPORT_WINDOW_SECS: i64 = 12 * 60 * 60;
/// A game missing from its bot's answers for this long is treated as finished.
const ENDED_AFTER_SECS: i64 = 10;
/// Without a creation time from the bot, a game gone longer than this is a different game.
const SAME_GAME_GAP_SECS: i64 = 2 * 60;
/// While nothing else changes, a running game's last-seen time is saved this often.
const SAVE_EVERY_SECS: i64 = 30;
/// Upper bound on what is kept, in case a bot churns through many short games.
const MAX_GAMES: usize = 1000;

static RECENT_GAMES: Lazy<RwLock<RecentGames>> = Lazy::new(|| RwLock::new(RecentGames::default()));

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

#[derive(Clone, Debug)]
pub struct RecentGame {
    /// Assigned here, and kept across restarts through the database.
    pub id: i64,
    pub bot: String,
    pub name: String,
    /// Unix seconds, as reported by the bot (0 if it sent none). With the name, it tells
    /// apart games whose "#N" counter started over after a bot restart.
    pub created_at: i64,
    /// Unix seconds the game started, from the bot, or when it was first seen running.
    pub started_at: i64,
    /// Everyone seen in the game while it ran, leavers included, in first-seen order.
    pub players: Vec<String>,
    first_seen: i64,
    last_seen: i64,
    /// When this game was last written to the database; not itself stored.
    saved_at: i64,
}

impl RecentGame {
    pub fn is_running(&self, now: i64) -> bool {
        now - self.last_seen < ENDED_AFTER_SECS
    }

    /// Seconds since the game was first seen running.
    pub fn since_start(&self, now: i64) -> i64 {
        (now - self.first_seen).max(0)
    }

    /// Seconds since the game was last seen.
    pub fn since_end(&self, now: i64) -> i64 {
        (now - self.last_seen).max(0)
    }

    fn is_reportable(&self, now: i64) -> bool {
        self.since_end(now) < REPORT_WINDOW_SECS
    }

    fn is_same_game(&self, bot: &str, game: &BotGame, now: i64) -> bool {
        if self.bot != bot || self.name != game.name {
            return false;
        }
        if self.created_at != 0 && game.created_at != 0 {
            return self.created_at == game.created_at;
        }
        // Without a creation time, a game that vanished a while ago is not the one
        // showing now: a restarted bot only reuses "#1" after a whole new lobby.
        now - self.last_seen < SAME_GAME_GAP_SECS
    }

    /// The player's name as the game recorded it, matched without regard to case.
    pub fn find_player(&self, name: &str) -> Option<&str> {
        self.players
            .iter()
            .find(|player| player.eq_ignore_ascii_case(name))
            .map(String::as_str)
    }
}

#[cfg(test)]
impl RecentGame {
    pub fn for_test(id: i64, name: &str, players: &[&str]) -> Self {
        RecentGame {
            id,
            bot: "bot1".to_string(),
            name: name.to_string(),
            created_at: 0,
            started_at: 0,
            players: players.iter().map(|player| player.to_string()).collect(),
            first_seen: 0,
            last_seen: 0,
            saved_at: 0,
        }
    }
}

#[derive(Default)]
pub struct RecentGames {
    /// Oldest first.
    games: Vec<RecentGame>,
    last_id: i64,
}

impl RecentGames {
    /// Takes in one answer from a bot and returns the games that need saving.
    pub fn record(&mut self, bot: &str, games: &[BotGame], now: i64) -> Vec<RecentGame> {
        let mut changed = Vec::new();

        // Lobbies are left out: nothing reportable happens before the game loads.
        for game in games.iter().filter(|game| game.phase != "lobby") {
            let (index, mut is_changed) = match self
                .games
                .iter()
                .position(|recent| recent.is_same_game(bot, game, now))
            {
                Some(index) => (index, false),
                None => {
                    self.last_id += 1;
                    self.games.push(RecentGame {
                        id: self.last_id,
                        bot: bot.to_string(),
                        name: game.name.clone(),
                        created_at: game.created_at,
                        started_at: now,
                        players: Vec::new(),
                        first_seen: now,
                        last_seen: now,
                        saved_at: now,
                    });
                    (self.games.len() - 1, true)
                }
            };

            let recent = &mut self.games[index];
            recent.last_seen = now;
            if let Some(started_at) = game.started_at {
                is_changed |= recent.started_at != started_at;
                recent.started_at = started_at;
            }
            for player in &game.players {
                if recent.find_player(&player.name).is_none() {
                    recent.players.push(player.name.clone());
                    is_changed = true;
                }
            }

            if is_changed || now - recent.saved_at >= SAVE_EVERY_SECS {
                recent.saved_at = now;
                changed.push(recent.clone());
            }
        }

        self.games.retain(|game| game.is_reportable(now));
        if self.games.len() > MAX_GAMES {
            let excess = self.games.len() - MAX_GAMES;
            self.games.drain(..excess);
        }

        changed
    }

    /// Games still inside the report window, newest first.
    pub fn list(&self, now: i64) -> Vec<RecentGame> {
        self.games
            .iter()
            .rev()
            .filter(|game| game.is_reportable(now))
            .cloned()
            .collect()
    }

    pub fn get(&self, id: i64, now: i64) -> Option<RecentGame> {
        self.games
            .iter()
            .find(|game| game.id == id && game.is_reportable(now))
            .cloned()
    }

    fn restore(&mut self, games: Vec<RecentGame>) {
        self.last_id = games.iter().map(|game| game.id).max().unwrap_or(0);
        self.games = games;
    }
}

/// Takes in one answer from a bot, including "not modified" ones, which still show its
/// games are running, and saves what changed.
pub async fn record(pool: &SqlitePool, bot: &str, games: &[BotGame]) {
    let now = unix_now();
    let changed = RECENT_GAMES.write().unwrap().record(bot, games, now);
    if changed.is_empty() {
        return;
    }

    // Only the report list depends on this, and the games stay in memory either way.
    if let Err(err) = save(pool, &changed, now).await {
        warn!("Saving recent games failed: {}", err);
    }
}

pub fn recent_games() -> Vec<RecentGame> {
    RECENT_GAMES.read().unwrap().list(unix_now())
}

pub fn find_recent_game(id: i64) -> Option<RecentGame> {
    RECENT_GAMES.read().unwrap().get(id, unix_now())
}

/// Reads back the games saved before a restart. Call once, before the first poll.
pub async fn load(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let games = read_saved(pool, unix_now()).await?;
    info!("Loaded {} recent games for reports", games.len());
    RECENT_GAMES.write().unwrap().restore(games);
    Ok(())
}

/// The saved games still inside the report window. Expired ones are deleted first: ids
/// carry on from the newest game read back, so an expired row left in the table could
/// otherwise share its id with a new game.
async fn read_saved(pool: &SqlitePool, now: i64) -> Result<Vec<RecentGame>, sqlx::Error> {
    sqlx::query("DELETE FROM recent_games WHERE last_seen <= ?")
        .bind(now - REPORT_WINDOW_SECS)
        .execute(pool)
        .await?;

    let rows = sqlx::query("SELECT * FROM recent_games ORDER BY id")
        .fetch_all(pool)
        .await?;

    Ok(rows.iter().map(map_recent_game).collect())
}

fn map_recent_game(row: &SqliteRow) -> RecentGame {
    let players: String = row.get("players");
    let last_seen = row.get("last_seen");
    RecentGame {
        id: row.get("id"),
        bot: row.get("bot"),
        name: row.get("name"),
        created_at: row.get("created_at"),
        started_at: row.get("started_at"),
        players: players.lines().map(str::to_string).collect(),
        first_seen: row.get("first_seen"),
        last_seen,
        saved_at: last_seen,
    }
}

async fn save(pool: &SqlitePool, games: &[RecentGame], now: i64) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    for game in games {
        sqlx::query(
            "INSERT INTO recent_games (id, bot, name, created_at, started_at, players, first_seen, last_seen) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (id) DO UPDATE SET bot = excluded.bot, name = excluded.name, \
             created_at = excluded.created_at, started_at = excluded.started_at, \
             players = excluded.players, first_seen = excluded.first_seen, \
             last_seen = excluded.last_seen",
        )
        .bind(game.id)
        .bind(&game.bot)
        .bind(&game.name)
        .bind(game.created_at)
        .bind(game.started_at)
        .bind(game.players.join("\n"))
        .bind(game.first_seen)
        .bind(game.last_seen)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM recent_games WHERE last_seen <= ?")
        .bind(now - REPORT_WINDOW_SECS)
        .execute(&mut *tx)
        .await?;

    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::room::BotPlayer;

    const START: i64 = 1_700_000_000;

    fn game(name: &str, created_at: i64, phase: &str, players: &[&str]) -> BotGame {
        BotGame {
            name: name.to_string(),
            map: String::new(),
            phase: phase.to_string(),
            created_at,
            started_at: None,
            open_slots: 0,
            players: players
                .iter()
                .map(|name| BotPlayer {
                    name: name.to_string(),
                    observer: false,
                    reconnecting: false,
                })
                .collect(),
        }
    }

    #[test]
    fn keeps_players_who_left_mid_game() {
        let mut recent = RecentGames::default();

        recent.record(
            "bot1",
            &[game("Fate #1", 100, "playing", &["alice", "bob"])],
            START,
        );
        recent.record(
            "bot1",
            &[game("Fate #1", 100, "playing", &["alice"])],
            START + 60,
        );

        let games = recent.list(START + 61);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].players, vec!["alice", "bob"]);
        assert_eq!(games[0].find_player("BOB"), Some("bob"));
    }

    #[test]
    fn a_restarted_counter_is_a_new_game() {
        let mut recent = RecentGames::default();

        recent.record(
            "bot1",
            &[game("Fate #1", 100, "playing", &["alice"])],
            START,
        );
        recent.record(
            "bot1",
            &[game("Fate #1", 900, "playing", &["carol"])],
            START + 60,
        );

        let games = recent.list(START + 61);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].players, vec!["carol"]);
        assert_ne!(games[0].id, games[1].id);
    }

    #[test]
    fn without_a_creation_time_a_long_gap_starts_a_new_game() {
        let mut recent = RecentGames::default();

        recent.record("bot1", &[game("Fate #1", 0, "playing", &["alice"])], START);
        // A brief outage of the status endpoint is still the same game.
        let blip = START + 30;
        recent.record("bot1", &[game("Fate #1", 0, "playing", &["bob"])], blip);
        assert_eq!(recent.list(blip).len(), 1);

        // After a bot restart the counter is back at #1, long after the old game ended.
        let restarted = blip + 10 * 60;
        recent.record(
            "bot1",
            &[game("Fate #1", 0, "playing", &["carol"])],
            restarted,
        );
        let games = recent.list(restarted);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].players, vec!["carol"]);
        assert_eq!(games[1].players, vec!["alice", "bob"]);
    }

    #[test]
    fn skips_lobbies_and_forgets_games_after_the_window() {
        let mut recent = RecentGames::default();

        recent.record("bot1", &[game("Fate #1", 100, "lobby", &["alice"])], START);
        assert!(recent.list(START).is_empty());

        recent.record(
            "bot1",
            &[game("Fate #2", 200, "playing", &["alice"])],
            START,
        );
        let id = recent.list(START)[0].id;
        assert!(recent.list(START)[0].is_running(START));
        assert!(!recent.list(START + ENDED_AFTER_SECS)[0].is_running(START + ENDED_AFTER_SECS));

        let almost = START + REPORT_WINDOW_SECS - 1;
        assert!(recent.get(id, almost).is_some());
        let later = START + REPORT_WINDOW_SECS;
        assert!(recent.get(id, later).is_none());
        recent.record("bot1", &[], later);
        assert!(recent.games.is_empty());
    }

    #[test]
    fn saves_changes_at_once_and_otherwise_every_little_while() {
        let mut recent = RecentGames::default();

        assert_eq!(
            recent
                .record(
                    "bot1",
                    &[game("Fate #1", 100, "playing", &["alice"])],
                    START
                )
                .len(),
            1
        );
        // Nothing new two seconds later.
        assert!(recent
            .record(
                "bot1",
                &[game("Fate #1", 100, "playing", &["alice"])],
                START + 2
            )
            .is_empty());
        // A new player is saved right away.
        assert_eq!(
            recent
                .record(
                    "bot1",
                    &[game("Fate #1", 100, "playing", &["bob"])],
                    START + 4
                )
                .len(),
            1
        );
        // Otherwise the last-seen time is saved after a while.
        assert!(recent
            .record("bot1", &[game("Fate #1", 100, "playing", &[])], START + 20)
            .is_empty());
        assert_eq!(
            recent
                .record("bot1", &[game("Fate #1", 100, "playing", &[])], START + 34)
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn games_survive_a_restart() {
        let pool = memory_pool().await;

        let now = unix_now();
        let mut before = RecentGames::default();
        let changed = before.record(
            "bot1",
            &[game("Fate #1", 100, "playing", &["alice", "bob"])],
            now,
        );
        save(&pool, &changed, now).await.unwrap();

        let mut after = RecentGames::default();
        after.restore(read_saved(&pool, now).await.unwrap());

        let games = after.list(now);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].name, "Fate #1");
        assert_eq!(games[0].players, vec!["alice", "bob"]);

        // New games keep counting up from the restored ids.
        after.record("bot1", &[game("Fate #2", 200, "playing", &["carol"])], now);
        assert_eq!(after.list(now)[0].id, games[0].id + 1);
    }

    #[tokio::test]
    async fn an_expired_game_never_lends_its_id_to_a_new_one() {
        let pool = memory_pool().await;

        // Saved long ago and never cleaned up, as when the service was down a while.
        let long_ago = unix_now() - REPORT_WINDOW_SECS - 60;
        let mut first_run = RecentGames::default();
        let changed = first_run.record(
            "bot1",
            &[game("Old #1", 100, "playing", &["alice"])],
            long_ago,
        );
        save(&pool, &changed, long_ago).await.unwrap();

        // The next run starts with nothing to restore, so its first game gets id 1 again.
        let now = unix_now();
        let mut second_run = RecentGames::default();
        second_run.restore(read_saved(&pool, now).await.unwrap());
        let changed = second_run.record("bot1", &[game("New #1", 900, "playing", &["bob"])], now);
        assert_eq!(changed[0].id, 1);
        save(&pool, &changed, now).await.unwrap();

        let saved = read_saved(&pool, now).await.unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "New #1");
        assert_eq!(saved[0].created_at, 900);
        assert_eq!(saved[0].players, vec!["bob"]);
    }

    async fn memory_pool() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }
}
