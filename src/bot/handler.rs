use crate::bot::bot::Bot;
use crate::bot::{commands, interactions};
use crate::settings::CONFIG;
use serenity::all::{GuildId, Interaction, Ready};
use serenity::async_trait;
use serenity::http::HttpError;
use serenity::prelude::*;
use std::error::Error as _;
use tracing::{error, info};

#[async_trait]
impl EventHandler for Bot {
    async fn ready(&self, ctx: Context, ready: Ready) {
        info!("{} is connected!", ready.user.name);

        let guild_id = GuildId::new(CONFIG.discord_server_id);

        match guild_id
            .set_commands(&ctx.http, commands::get_commands())
            .await
        {
            Ok(_) => {
                info!("Successfully registered application commands.");
            }
            Err(e) => {
                error!("Failed to register application commands: {}", discord_error_summary(&e));
            }
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Err(e) =
            interactions::handle_interaction(&self.database, &self.telnet, &ctx, &interaction).await
        {
            error!("Error handling interaction: {}", discord_error_summary(&e));
        }
    }
}

/// Describes a serenity error for the log. Its own Debug and Display output include the
/// request URL, and an interaction callback URL contains the interaction token.
pub(super) fn discord_error_summary(err: &serenity::Error) -> String {
    match err {
        serenity::Error::Http(HttpError::UnsuccessfulRequest(response)) => format!(
            "{} {}: {} (code {})",
            response.method, response.status_code, response.error.message, response.error.code
        ),
        serenity::Error::Http(HttpError::Request(request)) => match request.source() {
            Some(source) => format!("HTTP request failed: {}", source),
            None => "HTTP request failed".to_string(),
        },
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenity::http::ErrorResponse;

    #[tokio::test]
    async fn discord_error_summary_leaves_out_the_interaction_token() {
        let http_response = axum::http::Response::builder()
            .status(404)
            .body(r#"{"code":10062,"message":"Unknown interaction"}"#)
            .unwrap();
        let mut response =
            ErrorResponse::from_response(http_response.into(), reqwest::Method::POST).await;
        response.url = "https://discord.com/api/v10/interactions/1/SECRET_TOKEN/callback".to_string();
        let err = serenity::Error::Http(HttpError::UnsuccessfulRequest(response));

        // Guards the premise: serenity's own formatting really does carry the token.
        assert!(format!("{:?}", err).contains("SECRET_TOKEN"));

        let summary = discord_error_summary(&err);

        assert!(!summary.contains("SECRET_TOKEN"), "{}", summary);
        assert!(summary.contains("Unknown interaction"), "{}", summary);
        assert!(summary.contains("10062"), "{}", summary);
    }
}
