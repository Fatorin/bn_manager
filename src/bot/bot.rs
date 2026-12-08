use super::handler::discord_error_summary;
use crate::settings::CONFIG;
use crate::telnet;
use serenity::all::GatewayIntents;
use serenity::Client;
use std::time::Duration;
use tokio::sync::broadcast::Receiver;
use tokio::time::timeout;
use tracing::info;

pub struct Bot {
    pub database: sqlx::SqlitePool,
    pub telnet: telnet::ApiClient,
}

pub async fn start_discord_bot(
    database: sqlx::SqlitePool,
    shutdown: &mut Receiver<()>,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = &CONFIG.discord_token;

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let telnet_client = timeout(
        Duration::from_secs(30),
        telnet::ApiClient::start(&CONFIG.bn_server, &CONFIG.bn_username, &CONFIG.bn_password),
    )
    .await
    .map_err(|_| "Timeout while starting telnet client")?
    .map_err(|e| format!("Couldn't connect to BN server {:?}", e))?;

    let bot = Bot {
        database,
        telnet: telnet_client,
    };

    let mut client = Client::builder(&token, intents)
        .event_handler(bot)
        .await
        .map_err(|e| format!("Error creating client: {}", e))?;

    info!("Discord Bot starting...");

    tokio::select! {
        res = client.start() => {
            if let Err(why) = res {
                return Err(format!("Discord Bot starting failed: {}", discord_error_summary(&why)).into());
            }
        },
        _ = shutdown.recv() => {
            info!("Shutting down Discord Bot...");
            client.shard_manager.shutdown_all().await;
        }
    }

    Ok(())
}
