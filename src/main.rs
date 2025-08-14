mod commands;
mod database;
mod models;
mod game;
mod events;
mod falling_coins;

#[cfg(test)]
mod test;

use teloxide::prelude::*;
use dotenv::dotenv;
use sqlx::sqlite::SqlitePoolOptions;
use crate::commands::{handle_message, Command};

#[tokio::main]
async fn main() {
    dotenv().ok();
    pretty_env_logger::init();
    log::info!("Starting mining bot...");

    // Create bot with environment token
    let bot = Bot::from_env();
    
    // Test bot connection first
    match bot.get_me().await {
        Ok(me) => {
            log::info!("Bot connected successfully: @{}", me.username());
        }
        Err(e) => {
            log::error!("Failed to connect to bot: {}", e);
            log::info!("Continuing anyway - the bot may work once it starts polling...");
        }
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename("mining_bot.db")
                .create_if_missing(true),
        )
        .await
        .expect("Couldn't connect to database");

    // Run migrations
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Couldn't run database migrations");

    // Initialize game events
    events::init_events(&pool).await.expect("Failed to initialize events");

    let handler = Update::filter_message()
        .filter_command::<Command>()
        .endpoint(handle_message);

    log::info!("Bot is ready to receive messages!");

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![pool])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}