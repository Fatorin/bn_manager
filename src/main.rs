use std::net::SocketAddr;
use tokio::sync::broadcast;
use tracing::{error, info, warn, Level};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
mod bot;
mod database;
mod handler;
mod i18n;
mod model;
mod routes;
mod settings;
mod util;
mod telnet;
mod worker;

fn log_filter() -> Targets {
    // serenity's HTTP spans record whole requests (reply bodies with generated passwords,
    // interaction tokens in the route), and its warnings print the route.
    Targets::new()
        .with_default(Level::INFO)
        .with_target("serenity::http", Level::ERROR)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(log_filter())
        .init();

    info!("Starting application...");
    settings::init_config();

    let (shutdown_tx, _) = broadcast::channel(1);

    let sqlite = database::init_sqlite_pool().await?;

    if settings::CONFIG.mmr_enabled {
        info!("Connecting to MySQL...");
        database::init_mysql_pool().await;

        info!("Starting MMR worker...");
        worker::mmr::start_mmr_worker(shutdown_tx.subscribe());
    } else {
        info!("MMR feature disabled, skipping MySQL connection and MMR worker");
    }

    if settings::CONFIG.bot_status_urls.is_empty() {
        // /report picks its games from these bots, so without them it refuses every report.
        warn!("No bot status URLs configured: the room list is empty and /report will refuse reports");
    } else {
        // Games saved before a restart can still be reported; losing them only shortens
        // that list, so the service carries on without them.
        if let Err(err) = worker::recent_games::load(&sqlite).await {
            error!("Loading recent games failed: {}", err);
        }

        info!("Starting bot status worker...");
        worker::bot_status::start_bot_status_worker(&shutdown_tx, sqlite.clone());
    }

    let mut bot_shutdown_rx = shutdown_tx.subscribe();

    info!("Starting Discord bot...");
    let bot_async_task = bot::start_discord_bot(sqlite, &mut bot_shutdown_rx);
    
    let axum_shutdown_tx = shutdown_tx.clone();
    let app = routes::root::routes();
    info!("Starting Axum server on 0.0.0.0:3000...");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    let axum_server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = axum_shutdown_tx.subscribe().recv().await;
        info!("Axum server received shutdown signal");
    });
    let axum_async_task = async { axum_server.await };

    // Handle OS signals
    let signal_shutdown_tx = shutdown_tx.clone();
    tokio::spawn(async move {
        match tokio::signal::ctrl_c().await {
            Ok(()) => {
                info!("Received Ctrl+C signal, initiating shutdown...");
                let _ = signal_shutdown_tx.send(());
            }
            Err(err) => {
                error!("Failed to listen for Ctrl+C: {}", err);
            }
        }
    });

    tokio::select! {
        res = bot_async_task => {
            match res {
                Ok(_) => info!("Discord Bot shutdown complete"),
                Err(err) => {
                    error!("Discord Bot error: {:?}", err);
                }
            }
        },
        res = axum_async_task => {
            match res {
                Ok(_) => info!("Axum Server shutdown complete"),
                Err(err) => {
                    error!("Axum Server error: {:?}", err);
                }
            }
        },
    }



    info!("Sending final shutdown signal...");
    let _ = shutdown_tx.send(());
    info!("Application shutdown complete");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_filter_keeps_serenity_http_spans_and_warnings_out() {
        let filter = log_filter();

        assert!(!filter.would_enable("serenity::http::client", &Level::INFO));
        assert!(!filter.would_enable("serenity::http::client", &Level::WARN));
        assert!(!filter.would_enable("serenity::http::ratelimiting", &Level::INFO));
        assert!(filter.would_enable("serenity::gateway::shard", &Level::INFO));
        assert!(filter.would_enable("bn_manager", &Level::INFO));
        assert!(!filter.would_enable("bn_manager", &Level::DEBUG));
    }
}
