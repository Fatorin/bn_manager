use sqlx::mysql::MySqlPool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use tokio::sync::OnceCell;

use crate::settings::CONFIG;

static MYSQL_POOL: OnceCell<MySqlPool> = OnceCell::const_new();

/// Opens the bot's own SQLite database and brings its schema up to date.
pub async fn init_sqlite_pool() -> Result<SqlitePool, String> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&CONFIG.db_path)
                .create_if_missing(true),
        )
        .await
        .map_err(|e| format!("Couldn't connect to database: {}", e))?;

    // Migrations are embedded at compile time, so the running binary no longer
    // needs a ./migrations directory beside it. build.rs makes cargo rebuild
    // whenever a migration file is added or changed.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| format!("Couldn't run database migrations: {}", e))?;

    Ok(pool)
}

pub async fn init_mysql_pool() {
    let pool = MySqlPool::connect(&CONFIG.mysql_connection_string())
        .await
        .expect("Failed to connect to MySQL");
    MYSQL_POOL
        .set(pool)
        .expect("MySQL pool already initialized");
    tracing::info!("MySQL connection pool initialized");
}

pub fn mysql_pool() -> Option<&'static MySqlPool> {
    MYSQL_POOL.get()
}
