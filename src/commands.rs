// // src/commands.rs


// use teloxide::prelude::*;
// use teloxide::utils::command::BotCommands;
// use chrono::Utc;
// use sqlx::SqlitePool;
// use rand::Rng;
// use num_format::{Locale, ToFormattedString};

// use crate::falling_coins::{GameState, GameSession};
// use once_cell::sync::Lazy;
// // Add this global state
// static GAME_STATE: Lazy<GameState> = Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));

// use crate::{database::*, game::*, events::apply_event_modifiers, falling_coins::*};
// use crate::game::GameError;
// use super::game::format_leaderboard;

// #[derive(BotCommands, Clone, Debug)]
// #[command(rename_rule = "snake_case", description = "These commands are supported:")]
// pub enum Command {
//     #[command(description = "start the mining adventure!")]
//     Start,
//     #[command(description = "display this text.")]
//     Help,
//     #[command(description = "mine some resources!")]
//     Mine,
//     #[command(description = "check your balance.")]
//     Balance,
//     #[command(description = "upgrade your mining tools.")]
//     Upgrade,
//     #[command(description = "show player stats.")]
//     Stats,
//     #[command(description = "show leaderboards.")]
//     Leaderboard,
//     #[command(description = "view your inventory.")]
//     Inventory,
//     #[command(description = "buy items from shop.")]
//     Shop,
//     #[command(description = "trade with other players.")]
//     Trade,
//     #[command(description = "view active events.")]
//     Events,
//     #[command(description = "refill your energy.")]
//     Refill,
//     #[command(description = "view achievements.")]
//     Achievements,
//     #[command(description = "play the falling coins mini-game!")]
//     FallingCoins,
//     #[command(description = "tap a coin in the falling coins game.")]
//     Tap { position: u32 },
//     #[command(description = "check falling coins game status.")]
//     GameStatus,
//     #[command(description = "watch a video to refill energy and get paid.")]
//     WatchVideo,
// }

// pub async fn handle_message(
//     bot: Bot,
//     msg: Message,
//     cmd: Command,
//     pool: SqlitePool,
// ) -> ResponseResult<()> {
//     let user = msg.from().unwrap();
//     let chat_id = msg.chat.id;
    
//     match cmd {
//         Command::Start => handle_start(bot, pool, user, chat_id).await?,
//         Command::Help => {
//             bot.send_message(chat_id, Command::descriptions().to_string()).await?;
//         }
//         Command::Mine => handle_mine(bot, pool, user, chat_id).await?,
//         Command::Balance => handle_balance(bot, pool, user, chat_id).await?,
//         Command::Upgrade => handle_upgrade(bot, pool, user, chat_id).await?,
//         Command::Stats => handle_stats(bot, pool, user, chat_id).await?,
//         Command::Leaderboard => handle_leaderboard(bot, pool, chat_id).await?,
//         Command::Inventory => handle_inventory(bot, pool, user, chat_id).await?,
//         Command::Shop => handle_shop(bot, chat_id).await?,
//         Command::Trade => handle_trade(bot, pool, user, chat_id, &msg).await?,
//         Command::Events => handle_events(bot, pool, chat_id).await?,
//         Command::Refill => handle_refill(bot, pool, user, chat_id).await?,
//         Command::Achievements => handle_achievements(bot, pool, user, chat_id).await?,
//         Command::WatchVideo => handle_watch_video(bot, pool, user, chat_id).await?,
//         // Command::FallingCoins => handle_falling_coins(bot, pool, user, chat_id).await?,
//         // Command::Tap { position } => handle_tap(bot, pool, user, chat_id, position).await?,
//         Command::GameStatus => handle_game_status(bot, user, chat_id).await?,
//         Command::FallingCoins => handle_falling_coins(bot, pool, user, chat_id).await?,
//         Command::Tap(position) => handle_tap(bot, pool, user, chat_id, position).await?,
//     }
    
//     Ok(())
// }

// async fn handle_start(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     // Create or get player to ensure they're registered
//     let player = get_or_create_player(&pool, user).await.unwrap();
    
//     let welcome_message = format!(
//         "🎉 Welcome to the Mining Bot, {}! 🎉\n\n\
//          ⛏️ You are now a miner with:\n\
//          💰 {} coins\n\
//          🪙 {} gold\n\
//          💎 {} gems\n\
//          ⚡ {} energy\n\n\
//          🚀 Get started with these commands:\n\
//          /mine - Start mining resources!\n\
//          /falling_coins - Play the falling coins mini-game!\n\
//          /balance - Check your resources\n\
//          /stats - View your player stats\n\
//          /help - See all available commands\n\n\
//          Happy mining! ⛏️💎",
//         user.first_name,
//         player.coins.to_formatted_string(&Locale::en),
//         player.gold.to_formatted_string(&Locale::en),
//         player.gems.to_formatted_string(&Locale::en),
//         player.energy
//     );
    
//     bot.send_message(chat_id, welcome_message).await?;
//     Ok(())
// }

// async fn handle_mine(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let mut player = get_or_create_player(&pool, user).await.unwrap();
    
//     if !player.can_mine() {
//         bot.send_message(chat_id, "⛔ You don't have enough energy to mine! Use /refill to restore energy.").await?;
//         return Ok(());
//     }
    
//     match mine(&pool, &mut player).await {
//         Ok((coins, gold, gems, found_treasure)) => {
//             let mut message = format!(
//                 "⛏️ You mined:\n💰 {} coins\n🪙 {} gold\n💎 {} gems",
//                 coins.to_formatted_string(&Locale::en),
//                 gold.to_formatted_string(&Locale::en),
//                 gems.to_formatted_string(&Locale::en)
//             );
            
//             if found_treasure {
//                 message.push_str("\n\n🎉 You found a treasure chest! Bonus coins added!");
//             }
            
//             // Check for achievements
//             let achievements = check_achievements(&pool, player.user_id).await.unwrap_or_default();
//             for achievement in achievements {
//                 if achievement.condition == "first_mine" && player.mining_count == 1 {
//                     player.coins += achievement.reward;
//                     unlock_achievement(&pool, player.user_id, achievement.id).await.unwrap();
//                     message.push_str(&format!("\n\n🏆 Achievement Unlocked: {}! +{} coins!", 
//                                             achievement.name, achievement.reward));
//                 } else if achievement.condition == "mine_10_times" && player.mining_count >= 10 {
//                     player.coins += achievement.reward;
//                     unlock_achievement(&pool, player.user_id, achievement.id).await.unwrap();
//                     message.push_str(&format!("\n\n🏆 Achievement Unlocked: {}! +{} coins!", 
//                                             achievement.name, achievement.reward));
//                 }
//             }
            
//             // Apply event modifiers
//             let modified_reward = apply_event_modifiers(&pool, (coins, gold, gems)).await.unwrap_or((coins, gold, gems));
//             if modified_reward != (coins, gold, gems) {
//                 message.push_str("\n\n🎊 Event Bonus Applied! Your rewards have been increased!");
//             }
            
//             update_player(&pool, &player).await.unwrap();
//             bot.send_message(chat_id, message).await?;
//         }
//         Err(e) => {
//             bot.send_message(chat_id, format!("❌ Error: {}", e)).await?;
//         }
//     }
    
//     Ok(())
// }

// async fn handle_balance(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let player = get_or_create_player(&pool, user).await.unwrap();
//     bot.send_message(chat_id, player.format_resources()).await?;
//     Ok(())
// }

// async fn handle_upgrade(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let player = get_or_create_player(&pool, user).await.unwrap();
    
//     let pickaxe_cost = crate::game::calculate_upgrade_cost(&crate::game::ToolType::Pickaxe, &player);
//     let drill_cost = crate::game::calculate_upgrade_cost(&crate::game::ToolType::Drill, &player);
    
//     bot.send_message(
//         chat_id,
//         format!(
//             "🛠️ Upgrade Options:\n\n\
//              ⛏️ Pickaxe (Level {}): {} coins\n\
//              ⚙️ Drill (Level {}): {} coins\n\n\
//              Use /upgrade_pickaxe or /upgrade_drill to upgrade.",
//             player.pickaxe_level, 
//             pickaxe_cost.to_formatted_string(&Locale::en),
//             player.drill_level,
//             drill_cost.to_formatted_string(&Locale::en)
//         )
//     ).await?;
//     Ok(())
// }

// async fn handle_stats(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let player = get_or_create_player(&pool, user).await.unwrap();
    
//     bot.send_message(
//         chat_id,
//         format!(
//             "📊 Player Stats:\n\n\
//              👤 Username: {}\n\
//              ⛏️ Mining Count: {}\n\
//              ⛏️ Pickaxe Level: {}\n\
//              ⚙️ Drill Level: {}\n\
//              ⚡ Energy Capacity: {}\n\n{}",
//             player.username.as_deref().unwrap_or("unknown"),
//             player.mining_count,
//             player.pickaxe_level,
//             player.drill_level,
//             player.max_energy,
//             player.format_resources()
//         )
//     ).await?;
//     Ok(())
// }

// async fn handle_leaderboard(bot: Bot, pool: SqlitePool, chat_id: ChatId) -> ResponseResult<()> {
//     let resources = ["coins", "gold", "gems"];
//     let mut message = "🏆 Leaderboards 🏆\n\n".to_string();
    
//     for resource in resources {
//         let players = get_leaderboard(&pool, resource, 5).await.unwrap_or_default();
//         message.push_str(&format_leaderboard(players, resource));
//         message.push_str("\n");
//     }
    
//     bot.send_message(chat_id, message).await?;
//     Ok(())
// }

// async fn handle_inventory(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let inventory = get_inventory(&pool, user.id.0 as i64).await.unwrap_or_default();
    
//     if inventory.is_empty() {
//         bot.send_message(chat_id, "📦 Your inventory is empty. Visit the /shop to buy items!").await?;
//         return Ok(());
//     }
    
//     let mut message = "📦 Your Inventory:\n\n".to_string();
//     for item in inventory {
//         message.push_str(&format!("🛍️ Item #{}: x{}\n", item.item_id, item.quantity));
//     }
    
//     bot.send_message(chat_id, message).await?;
//     Ok(())
// }

// async fn handle_shop(bot: Bot, chat_id: ChatId) -> ResponseResult<()> {
//     bot.send_message(
//         chat_id,
//         "🛒 Mining Shop:\n\n\
//          🔋 Energy Drink (Restores 50 energy) - 500 coins\n\
//          ⚡ Super Charger (Permanently +10 max energy) - 2000 coins\n\
//          💎 Gem Finder (Increases gem chance) - 5000 coins\n\n\
//          Use /buy_energy, /buy_charger, or /buy_finder to purchase."
//     ).await?;
//     Ok(())
// }

// async fn handle_trade(
//     bot: Bot, 
//     pool: SqlitePool, 
//     user: &teloxide::types::User, 
//     chat_id: ChatId,
//     msg: &Message,
// ) -> ResponseResult<()> {
//     let text = msg.text().unwrap_or("");
//     let parts: Vec<&str> = text.split_whitespace().collect();
    
//     if parts.len() < 2 {
//         bot.send_message(
//             chat_id,
//             "🔄 Trade Usage:\n/trade @username offer_coins offer_gold offer_gems request_coins request_gold request_gems\n\n\
//              Example: /trade @miner123 100 5 0 0 0 1"
//         ).await?;
//         return Ok(());
//     }
    
//     let target_username = parts[1].trim_start_matches('@');
//     let player = get_or_create_player(&pool, user).await.unwrap();
    
//     // Parse trade parameters
//     let offer = (
//         parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
//         parts.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
//         parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
//     );
    
//     let request = (
//         parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
//         parts.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
//         parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
//     );
    
//     // Validate offer
//     if player.coins < offer.0 || player.gold < offer.1 || player.gems < offer.2 {
//         bot.send_message(chat_id, "❌ You don't have enough resources for this trade.").await?;
//         return Ok(());
//     }
    
//     // Create trade offer
//     match create_trade_offer(
//         &pool, 
//         player.user_id, 
//         target_username.parse().unwrap_or(0), 
//         offer, 
//         request
//     ).await {
//         Ok(offer_id) => {
//             bot.send_message(
//                 chat_id,
//                 format!(
//                     "✅ Trade offer #{} created!\n\
//                      📤 You offered: {} coins, {} gold, {} gems\n\
//                      📥 Requested: {} coins, {} gold, {} gems\n\n\
//                      The recipient can use /accept_trade {} to accept.",
//                     offer_id,
//                     offer.0, offer.1, offer.2,
//                     request.0, request.1, request.2,
//                     offer_id
//                 )
//             ).await?;
//         }
//         Err(_) => {
//             bot.send_message(chat_id, "❌ Failed to create trade offer.").await?;
//         }
//     }
    
//     Ok(())
// }

// async fn handle_events(bot: Bot, pool: SqlitePool, chat_id: ChatId) -> ResponseResult<()> {
//     let events = get_active_events(&pool).await.unwrap_or_default();
    
//     if events.is_empty() {
//         bot.send_message(chat_id, "📅 There are no active events at the moment. Check back later!").await?;
//         return Ok(());
//     }
    
//     let mut message = "🎉 Active Events 🎉\n\n".to_string();
//     for event in events {
//         message.push_str(&format!(
//             "🌟 {}: {}\n⏱️ Ends in: {} hours\n\n",
//             event.name,
//             event.description,
//             (event.end_time - Utc::now()).num_hours()
//         ));
//     }
    
//     bot.send_message(chat_id, message).await?;
//     Ok(())
// }

// async fn handle_refill(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let mut player = get_or_create_player(&pool, user).await.unwrap();
//     let now = Utc::now();
    
//     // Check if enough time has passed since last refill
//     if let Some(last_refill) = player.last_energy_refill {
//         let hours_since = (now - last_refill).num_hours();
//         if hours_since < 4 {
//             bot.send_message(
//                 chat_id,
//                 format!("⏳ You can only refill energy once every 4 hours. Come back in {} hours.\nAlternatively, use /watch_video to refill now and get paid!", 4 - hours_since)
//             ).await?;
//             return Ok(());
//         }
//     }
    
//     player.energy = player.max_energy;
//     player.last_energy_refill = Some(now);
//     update_player(&pool, &player).await.unwrap();
    
//     bot.send_message(chat_id, "⚡ Your energy has been fully restored!").await?;
//     Ok(())
// }

// async fn handle_watch_video(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let mut player = get_or_create_player(&pool, user).await.unwrap();
//     let now = Utc::now();
    
//     // Check cooldown (1 hour for video refill)
//     if let Some(last_refill) = player.last_energy_refill {
//         let hours_since = (now - last_refill).num_hours();
//         if hours_since < 1 {
//             bot.send_message(
//                 chat_id,
//                 format!("⏳ You can only watch a video to refill once every hour. Come back in {} minutes.", 60 - (now - last_refill).num_minutes())
//             ).await?;
//             return Ok(());
//         }
//     }
    
//     // Refill energy and add payment
//     player.energy = player.max_energy;
//     player.coins += 50;
//     player.last_energy_refill = Some(now);
//     update_player(&pool, &player).await.unwrap();
    
//     let message = format!(
//         "📺 Watch this video to complete your refill and get paid 50 coins!\n\
//         Video Link: https://www.youtube.com/watch?v=dQw4w9WgXcQ\n\n\
//         ⚡ Energy refilled! 💰 +50 coins added!"
//     );
    
//     bot.send_message(chat_id, message).await?;
//     Ok(())
// }

// async fn handle_achievements(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
//     let achievements = check_achievements(&pool, user.id.0 as i64).await.unwrap_or_default();
    
//     if achievements.is_empty() {
//         bot.send_message(chat_id, "🏆 You've unlocked all available achievements!").await?;
//         return Ok(());
//     }
    
//     let mut message = "🏆 Available Achievements:\n\n".to_string();
//     for achievement in achievements {
//         message.push_str(&format!(
//             "🌟 {}: {}\n🎁 Reward: {} coins\n\n",
//             achievement.name,
//             achievement.description,
//             achievement.reward.to_formatted_string(&Locale::en)
//         ));
//     }
    
//     bot.send_message(chat_id, message).await?;
//     Ok(())
// }

// // // New falling coins game handlers
// // async fn handle_falling_coins(
// //     bot: Bot,
// //     pool: SqlitePool,
// //     user: &teloxide::types::User,
// //     chat_id: ChatId,
// // ) -> ResponseResult<()> {
// //     match start_falling_coins_game(&pool, user.id.0 as i64).await {
// //         Ok(message) => {
// //             bot.send_message(chat_id, message).await?;
// //         }
// //         Err(e) => {
// //             bot.send_message(chat_id, format!("❌ Error starting game: {}", e)).await?;
// //         }
// //     }
// //     Ok(())
// // }

// // async fn handle_tap(
// //     bot: Bot,
// //     pool: SqlitePool,
// //     user: &teloxide::types::User,
// //     chat_id: ChatId,
// //     position: u32,
// // ) -> ResponseResult<()> {
// //     if position < 1 || position > 5 {
// //         bot.send_message(chat_id, "❌ Invalid position! Use numbers 1-5.").await?;
// //         return Ok(());
// //     }
    
// //     match tap_falling_coin(&pool, user.id.0 as i64, position).await {
// //         Ok(message) => {
// //             bot.send_message(chat_id, message).await?;
// //         }
// //         Err(e) => {
// //             bot.send_message(chat_id, format!("❌ Error: {}", e)).await?;
// //         }
// //     }
// //     Ok(())
// // }

// // Add new handler functions
// async fn handle_falling_coins(
//     bot: Bot,
//     pool: SqlitePool,
//     user: &teloxide::types::User,
//     chat_id: ChatId,
// ) -> ResponseResult<()> {
//     let mut player = get_or_create_player(&pool, user).await.unwrap();
    
//     // Check if player has enough energy
//     if player.energy < 20 {
//         bot.send_message(chat_id, "⛔ You need at least 20 energy to play the falling coins game! Use /refill to restore energy.").await?;
//         return Ok(());
//     }
    
//     // Create new game session
//     let mut session = GameSession::new(user.id.0 as i64);
//     session.spawn_coin(); // Start with one coin
    
//     // Store game session
//     {
//         let mut games = GAME_STATE.lock().await;
//         games.insert(user.id.0 as i64, session);
//     }
    
//     // Deduct energy
//     player.energy -= 20;
//     update_player(&pool, &player).await.unwrap();
    
//     let board = {
//         let games = GAME_STATE.lock().await;
//         if let Some(session) = games.get(&user.id.0 as i64) {
//             session.render_game_board()
//         } else {
//             "Failed to start game".to_string()
//         }
//     };
    
//     bot.send_message(chat_id, format!("{}\n\n⚡ Energy consumed: 20", board)).await?;
//     Ok(())
// }

// async fn handle_tap(
//     bot: Bot,
//     pool: SqlitePool,
//     user: &teloxide::types::User,
//     chat_id: ChatId,
//     position: u32,
// ) -> ResponseResult<()> {
//     if position < 1 || position > 5 {
//         bot.send_message(chat_id, "❌ Invalid position! Please choose between 1-5").await?;
//         return Ok(());
//     }
    
//     let mut games = GAME_STATE.lock().await;
    
//     if let Some(session) = games.get_mut(&user.id.0 as i64) {
//         if !session.game.game_active {
//             bot.send_message(chat_id, "❌ Game is not active. Start a new game with /falling_coins").await?;
//             return Ok(());
//         }
        
//         if session.game.is_expired() {
//             session.game.game_active = false;
//             bot.send_message(chat_id, "⏰ Game expired due to inactivity. Start a new game with /falling_coins").await?;
//             return Ok(());
//         }
        
//         // Remove expired coins
//         session.remove_expired_coins();
        
//         // Try to tap coin
//         if let Some(coin) = session.tap_coin(position) {
//             let mut message = match coin.coin_type {
//                 CoinType::Good => format!("💰 Nice! You caught a coin worth {} points!", coin.value),
//                 CoinType::Bonus => format!("🌟 Excellent! Bonus coin worth {} points!", coin.value * 2),
//                 CoinType::Gem => format!("💎 Amazing! You found a gem worth 50 points!"),
//                 CoinType::Bad => {
//                     if session.game.bad_coins_hit >= 3 {
//                         format!("💣 Oh no! You hit a bad coin and lost the game!\nFinal Score: {}", session.game.score)
//                     } else {
//                         format!("💣 Ouch! Bad coin hit! Lives remaining: {}", 3 - session.game.bad_coins_hit)
//                     }
//                 }
//             };
            
//             // Check if game is over
//             if !session.game.game_active {
//                 // Award final rewards
//                 let final_rewards = calculate_game_rewards(&session.game);
//                 let mut player = get_or_create_player(&pool, user).await.unwrap();
//                 player.coins += final_rewards.0;
//                 player.gold += final_rewards.1;
//                 player.gems += final_rewards.2;
//                 update_player(&pool, &player).await.unwrap();
                
//                 message.push_str(&format!(
//                     "\n\n🎉 Game Over! Final Rewards:\n💰 {} coins\n🪙 {} gold\n💎 {} gems",
//                     final_rewards.0, final_rewards.1, final_rewards.2
//                 ));
                
//                 // Remove game session
//                 games.remove(&user.id.0 as i64);
//                 bot.send_message(chat_id, message).await?;
//                 return Ok(());
//             }
            
//             // Spawn new coin occasionally
//             if rand::thread_rng().gen::<f32>() < session.game.get_coin_spawn_rate() {
//                 session.spawn_coin();
//             }
            
//             message.push_str("\n\n");
//             message.push_str(&session.render_game_board());
//             bot.send_message(chat_id, message).await?;
//         } else {
//             bot.send_message(chat_id, "❌ No coin at that position! Try again.").await?;
//         }
//     } else {
//         bot.send_message(chat_id, "❌ No active game found. Start a new game with /falling_coins").await?;
//     }
    
//     Ok(())
// }

// fn calculate_game_rewards(game: &FallingCoinsGame) -> (i64, i64, i64) {
//     let base_coins = game.score as i64;
//     let gold = (game.coins_collected / 5) as i64; // 1 gold per 5 coins collected
//     let gems = (game.level - 1) as i64; // 1 gem per level reached (minus starting level)
    
//     (base_coins, gold, gems)
// }

// async fn handle_game_status(
//     bot: Bot,
//     user: &teloxide::types::User,
//     chat_id: ChatId,
// ) -> ResponseResult<()> {
//     match get_game_status(user.id.0 as i64).await {
//         Ok(message) => {
//             bot.send_message(chat_id, message).await?;
//         }
//         Err(e) => {
//             bot.send_message(chat_id, format!("❌ Error: {}", e)).await?;
//         }
//     }
//     Ok(())
// }


// src/commands.rs

use teloxide::prelude::*;
use teloxide::utils::command::BotCommands;
use chrono::Utc;
use sqlx::SqlitePool;
use rand::Rng;
use num_format::{Locale, ToFormattedString};
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;

use crate::falling_coins::{GameState, GameSession, FallingCoinsGame, CoinType};
use once_cell::sync::Lazy;
// Add this global state - fixed with proper imports
static GAME_STATE: Lazy<GameState> = Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));

use crate::{database::*, game::*, events::apply_event_modifiers, falling_coins::*};
// Removed unused import
use super::game::format_leaderboard;

#[derive(BotCommands, Clone, Debug)]
#[command(rename_rule = "snake_case", description = "These commands are supported:")]
pub enum Command {
    #[command(description = "start the mining adventure!")]
    Start,
    #[command(description = "display this text.")]
    Help,
    #[command(description = "mine some resources!")]
    Mine,
    #[command(description = "check your balance.")]
    Balance,
    #[command(description = "upgrade your mining tools.")]
    Upgrade,
    #[command(description = "show player stats.")]
    Stats,
    #[command(description = "show leaderboards.")]
    Leaderboard,
    #[command(description = "view your inventory.")]
    Inventory,
    #[command(description = "buy items from shop.")]
    Shop,
    #[command(description = "trade with other players.")]
    Trade,
    #[command(description = "view active events.")]
    Events,
    #[command(description = "refill your energy.")]
    Refill,
    #[command(description = "view achievements.")]
    Achievements,
    #[command(description = "play the falling coins mini-game!")]
    FallingCoins,
    #[command(description = "tap a coin in the falling coins game.")]
    Tap { position: u32 }, // Fixed: using struct syntax
    #[command(description = "check falling coins game status.")]
    GameStatus,
    #[command(description = "watch a video to refill energy and get paid.")]
    WatchVideo,
}

pub async fn handle_message(
    bot: Bot,
    msg: Message,
    cmd: Command,
    pool: SqlitePool,
) -> ResponseResult<()> {
    let user = msg.from().unwrap();
    let chat_id = msg.chat.id;
    
    match cmd {
        Command::Start => handle_start(bot, pool, user, chat_id).await?,
        Command::Help => {
            bot.send_message(chat_id, Command::descriptions().to_string()).await?;
        }
        Command::Mine => handle_mine(bot, pool, user, chat_id).await?,
        Command::Balance => handle_balance(bot, pool, user, chat_id).await?,
        Command::Upgrade => handle_upgrade(bot, pool, user, chat_id).await?,
        Command::Stats => handle_stats(bot, pool, user, chat_id).await?,
        Command::Leaderboard => handle_leaderboard(bot, pool, chat_id).await?,
        Command::Inventory => handle_inventory(bot, pool, user, chat_id).await?,
        Command::Shop => handle_shop(bot, chat_id).await?,
        Command::Trade => handle_trade(bot, pool, user, chat_id, &msg).await?,
        Command::Events => handle_events(bot, pool, chat_id).await?,
        Command::Refill => handle_refill(bot, pool, user, chat_id).await?,
        Command::Achievements => handle_achievements(bot, pool, user, chat_id).await?,
        Command::WatchVideo => handle_watch_video(bot, pool, user, chat_id).await?,
        Command::FallingCoins => handle_falling_coins(bot, pool, user, chat_id).await?,
        Command::Tap { position } => handle_tap(bot, pool, user, chat_id, position).await?, // Fixed: using struct syntax
        Command::GameStatus => handle_game_status(bot, user, chat_id).await?,
    }
    
    Ok(())
}

async fn handle_start(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    // Create or get player to ensure they're registered
    let player = get_or_create_player(&pool, user).await.unwrap();
    
    let welcome_message = format!(
        "🎉 Welcome to the Mining Bot, {}! 🎉\n\n\
         ⛏️ You are now a miner with:\n\
         💰 {} coins\n\
         🪙 {} gold\n\
         💎 {} gems\n\
         ⚡ {} energy\n\n\
         🚀 Get started with these commands:\n\
         /mine - Start mining resources!\n\
         /falling_coins - Play the falling coins mini-game!\n\
         /balance - Check your resources\n\
         /stats - View your player stats\n\
         /help - See all available commands\n\n\
         Happy mining! ⛏️💎",
        user.first_name,
        player.coins.to_formatted_string(&Locale::en),
        player.gold.to_formatted_string(&Locale::en),
        player.gems.to_formatted_string(&Locale::en),
        player.energy
    );
    
    bot.send_message(chat_id, welcome_message).await?;
    Ok(())
}

async fn handle_mine(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let mut player = get_or_create_player(&pool, user).await.unwrap();
    
    if !player.can_mine() {
        bot.send_message(chat_id, "⛔ You don't have enough energy to mine! Use /refill to restore energy.").await?;
        return Ok(());
    }
    
    match mine(&pool, &mut player).await {
        Ok((coins, gold, gems, found_treasure)) => {
            let mut message = format!(
                "⛏️ You mined:\n💰 {} coins\n🪙 {} gold\n💎 {} gems",
                coins.to_formatted_string(&Locale::en),
                gold.to_formatted_string(&Locale::en),
                gems.to_formatted_string(&Locale::en)
            );
            
            if found_treasure {
                message.push_str("\n\n🎉 You found a treasure chest! Bonus coins added!");
            }
            
            // Check for achievements
            let achievements = check_achievements(&pool, player.user_id).await.unwrap_or_default();
            for achievement in achievements {
                if achievement.condition == "first_mine" && player.mining_count == 1 {
                    player.coins += achievement.reward;
                    unlock_achievement(&pool, player.user_id, achievement.id).await.unwrap();
                    message.push_str(&format!("\n\n🏆 Achievement Unlocked: {}! +{} coins!", 
                                            achievement.name, achievement.reward));
                } else if achievement.condition == "mine_10_times" && player.mining_count >= 10 {
                    player.coins += achievement.reward;
                    unlock_achievement(&pool, player.user_id, achievement.id).await.unwrap();
                    message.push_str(&format!("\n\n🏆 Achievement Unlocked: {}! +{} coins!", 
                                            achievement.name, achievement.reward));
                }
            }
            
            // Apply event modifiers
            let modified_reward = apply_event_modifiers(&pool, (coins, gold, gems)).await.unwrap_or((coins, gold, gems));
            if modified_reward != (coins, gold, gems) {
                message.push_str("\n\n🎊 Event Bonus Applied! Your rewards have been increased!");
            }
            
            update_player(&pool, &player).await.unwrap();
            bot.send_message(chat_id, message).await?;
        }
        Err(e) => {
            bot.send_message(chat_id, format!("❌ Error: {}", e)).await?;
        }
    }
    
    Ok(())
}

async fn handle_balance(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let player = get_or_create_player(&pool, user).await.unwrap();
    bot.send_message(chat_id, player.format_resources()).await?;
    Ok(())
}

async fn handle_upgrade(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let player = get_or_create_player(&pool, user).await.unwrap();
    
    let pickaxe_cost = crate::game::calculate_upgrade_cost(&crate::game::ToolType::Pickaxe, &player);
    let drill_cost = crate::game::calculate_upgrade_cost(&crate::game::ToolType::Drill, &player);
    
    bot.send_message(
        chat_id,
        format!(
            "🛠️ Upgrade Options:\n\n\
             ⛏️ Pickaxe (Level {}): {} coins\n\
             ⚙️ Drill (Level {}): {} coins\n\n\
             Use /upgrade_pickaxe or /upgrade_drill to upgrade.",
            player.pickaxe_level, 
            pickaxe_cost.to_formatted_string(&Locale::en),
            player.drill_level,
            drill_cost.to_formatted_string(&Locale::en)
        )
    ).await?;
    Ok(())
}

async fn handle_stats(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let player = get_or_create_player(&pool, user).await.unwrap();
    
    bot.send_message(
        chat_id,
        format!(
            "📊 Player Stats:\n\n\
             👤 Username: {}\n\
             ⛏️ Mining Count: {}\n\
             ⛏️ Pickaxe Level: {}\n\
             ⚙️ Drill Level: {}\n\
             ⚡ Energy Capacity: {}\n\n{}",
            player.username.as_deref().unwrap_or("unknown"),
            player.mining_count,
            player.pickaxe_level,
            player.drill_level,
            player.max_energy,
            player.format_resources()
        )
    ).await?;
    Ok(())
}

async fn handle_leaderboard(bot: Bot, pool: SqlitePool, chat_id: ChatId) -> ResponseResult<()> {
    let resources = ["coins", "gold", "gems"];
    let mut message = "🏆 Leaderboards 🏆\n\n".to_string();
    
    for resource in resources {
        let players = get_leaderboard(&pool, resource, 5).await.unwrap_or_default();
        message.push_str(&format_leaderboard(players, resource));
        message.push_str("\n");
    }
    
    bot.send_message(chat_id, message).await?;
    Ok(())
}

async fn handle_inventory(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let inventory = get_inventory(&pool, user.id.0 as i64).await.unwrap_or_default();
    
    if inventory.is_empty() {
        bot.send_message(chat_id, "📦 Your inventory is empty. Visit the /shop to buy items!").await?;
        return Ok(());
    }
    
    let mut message = "📦 Your Inventory:\n\n".to_string();
    for item in inventory {
        message.push_str(&format!("🛍️ Item #{}: x{}\n", item.item_id, item.quantity));
    }
    
    bot.send_message(chat_id, message).await?;
    Ok(())
}

async fn handle_shop(bot: Bot, chat_id: ChatId) -> ResponseResult<()> {
    bot.send_message(
        chat_id,
        "🛒 Mining Shop:\n\n\
         🔋 Energy Drink (Restores 50 energy) - 500 coins\n\
         ⚡ Super Charger (Permanently +10 max energy) - 2000 coins\n\
         💎 Gem Finder (Increases gem chance) - 5000 coins\n\n\
         Use /buy_energy, /buy_charger, or /buy_finder to purchase."
    ).await?;
    Ok(())
}

async fn handle_trade(
    bot: Bot, 
    pool: SqlitePool, 
    user: &teloxide::types::User, 
    chat_id: ChatId,
    msg: &Message,
) -> ResponseResult<()> {
    let text = msg.text().unwrap_or("");
    let parts: Vec<&str> = text.split_whitespace().collect();
    
    if parts.len() < 2 {
        bot.send_message(
            chat_id,
            "🔄 Trade Usage:\n/trade @username offer_coins offer_gold offer_gems request_coins request_gold request_gems\n\n\
             Example: /trade @miner123 100 5 0 0 0 1"
        ).await?;
        return Ok(());
    }
    
    let target_username = parts[1].trim_start_matches('@');
    let player = get_or_create_player(&pool, user).await.unwrap();
    
    // Parse trade parameters
    let offer = (
        parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        parts.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
        parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
    );
    
    let request = (
        parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
        parts.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
        parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
    );
    
    // Validate offer
    if player.coins < offer.0 || player.gold < offer.1 || player.gems < offer.2 {
        bot.send_message(chat_id, "❌ You don't have enough resources for this trade.").await?;
        return Ok(());
    }
    
    // Create trade offer
    match create_trade_offer(
        &pool, 
        player.user_id, 
        target_username.parse().unwrap_or(0), 
        offer, 
        request
    ).await {
        Ok(offer_id) => {
            bot.send_message(
                chat_id,
                format!(
                    "✅ Trade offer #{} created!\n\
                     📤 You offered: {} coins, {} gold, {} gems\n\
                     📥 Requested: {} coins, {} gold, {} gems\n\n\
                     The recipient can use /accept_trade {} to accept.",
                    offer_id,
                    offer.0, offer.1, offer.2,
                    request.0, request.1, request.2,
                    offer_id
                )
            ).await?;
        }
        Err(_) => {
            bot.send_message(chat_id, "❌ Failed to create trade offer.").await?;
        }
    }
    
    Ok(())
}

async fn handle_events(bot: Bot, pool: SqlitePool, chat_id: ChatId) -> ResponseResult<()> {
    let events = get_active_events(&pool).await.unwrap_or_default();
    
    if events.is_empty() {
        bot.send_message(chat_id, "📅 There are no active events at the moment. Check back later!").await?;
        return Ok(());
    }
    
    let mut message = "🎉 Active Events 🎉\n\n".to_string();
    for event in events {
        message.push_str(&format!(
            "🌟 {}: {}\n⏱️ Ends in: {} hours\n\n",
            event.name,
            event.description,
            (event.end_time - Utc::now()).num_hours()
        ));
    }
    
    bot.send_message(chat_id, message).await?;
    Ok(())
}

async fn handle_refill(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let mut player = get_or_create_player(&pool, user).await.unwrap();
    let now = Utc::now();
    
    // Check if enough time has passed since last refill
    if let Some(last_refill) = player.last_energy_refill {
        let hours_since = (now - last_refill).num_hours();
        if hours_since < 4 {
            bot.send_message(
                chat_id,
                format!("⏳ You can only refill energy once every 4 hours. Come back in {} hours.\nAlternatively, use /watch_video to refill now and get paid!", 4 - hours_since)
            ).await?;
            return Ok(());
        }
    }
    
    player.energy = player.max_energy;
    player.last_energy_refill = Some(now);
    update_player(&pool, &player).await.unwrap();
    
    bot.send_message(chat_id, "⚡ Your energy has been fully restored!").await?;
    Ok(())
}

async fn handle_watch_video(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let mut player = get_or_create_player(&pool, user).await.unwrap();
    let now = Utc::now();
    
    // Check cooldown (1 hour for video refill)
    if let Some(last_refill) = player.last_energy_refill {
        let hours_since = (now - last_refill).num_hours();
        if hours_since < 1 {
            bot.send_message(
                chat_id,
                format!("⏳ You can only watch a video to refill once every hour. Come back in {} minutes.", 60 - (now - last_refill).num_minutes())
            ).await?;
            return Ok(());
        }
    }
    
    // Refill energy and add payment
    player.energy = player.max_energy;
    player.coins += 50;
    player.last_energy_refill = Some(now);
    update_player(&pool, &player).await.unwrap();
    
    let message = format!(
        "📺 Watch this video to complete your refill and get paid 50 coins!\n\
        Video Link: https://www.youtube.com/watch?v=dQw4w9WgXcQ\n\n\
        ⚡ Energy refilled! 💰 +50 coins added!"
    );
    
    bot.send_message(chat_id, message).await?;
    Ok(())
}

async fn handle_achievements(bot: Bot, pool: SqlitePool, user: &teloxide::types::User, chat_id: ChatId) -> ResponseResult<()> {
    let achievements = check_achievements(&pool, user.id.0 as i64).await.unwrap_or_default();
    
    if achievements.is_empty() {
        bot.send_message(chat_id, "🏆 You've unlocked all available achievements!").await?;
        return Ok(());
    }
    
    let mut message = "🏆 Available Achievements:\n\n".to_string();
    for achievement in achievements {
        message.push_str(&format!(
            "🌟 {}: {}\n🎁 Reward: {} coins\n\n",
            achievement.name,
            achievement.description,
            achievement.reward.to_formatted_string(&Locale::en)
        ));
    }
    
    bot.send_message(chat_id, message).await?;
    Ok(())
}

// Add new handler functions
async fn handle_falling_coins(
    bot: Bot,
    pool: SqlitePool,
    user: &teloxide::types::User,
    chat_id: ChatId,
) -> ResponseResult<()> {
    let mut player = get_or_create_player(&pool, user).await.unwrap();
    
    // Check if player has enough energy
    if player.energy < 20 {
        bot.send_message(chat_id, "⛔ You need at least 20 energy to play the falling coins game! Use /refill to restore energy.").await?;
        return Ok(());
    }
    
    // Create new game session
    let mut session = GameSession::new(user.id.0 as i64);
    session.spawn_coin(); // Start with one coin
    
    // Store game session
    {
        let mut games = GAME_STATE.lock().await;
        games.insert(user.id.0 as i64, session);
    }
    
    // Deduct energy
    player.energy -= 20;
    update_player(&pool, &player).await.unwrap();
    
    let board = {
        let games = GAME_STATE.lock().await;
        // Fixed: proper key type handling
        if let Some(session) = games.get(&(user.id.0 as i64)) {
            session.render_game_board()
        } else {
            "Failed to start game".to_string()
        }
    };
    
    bot.send_message(chat_id, format!("{}\n\n⚡ Energy consumed: 20", board)).await?;
    Ok(())
}

async fn handle_tap(
    bot: Bot,
    pool: SqlitePool,
    user: &teloxide::types::User,
    chat_id: ChatId,
    position: u32,
) -> ResponseResult<()> {
    if position < 1 || position > 5 {
        bot.send_message(chat_id, "❌ Invalid position! Please choose between 1-5").await?;
        return Ok(());
    }
    
    let mut games = GAME_STATE.lock().await;
    
    // Fixed: proper key type handling
    if let Some(session) = games.get_mut(&(user.id.0 as i64)) {
        if !session.game.game_active {
            bot.send_message(chat_id, "❌ Game is not active. Start a new game with /falling_coins").await?;
            return Ok(());
        }
        
        if session.game.is_expired() {
            session.game.game_active = false;
            bot.send_message(chat_id, "⏰ Game expired due to inactivity. Start a new game with /falling_coins").await?;
            return Ok(());
        }
        
        // Remove expired coins
        session.remove_expired_coins();
        
        // Try to tap coin
        if let Some(coin) = session.tap_coin(position) {
            let mut message = match coin.coin_type {
                CoinType::Good => format!("💰 Nice! You caught a coin worth {} points!", coin.value),
                CoinType::Bonus => format!("🌟 Excellent! Bonus coin worth {} points!", coin.value * 2),
                CoinType::Gem => format!("💎 Amazing! You found a gem worth 50 points!"),
                CoinType::Bad => {
                    if session.game.bad_coins_hit >= 3 {
                        format!("💣 Oh no! You hit a bad coin and lost the game!\nFinal Score: {}", session.game.score)
                    } else {
                        format!("💣 Ouch! Bad coin hit! Lives remaining: {}", 3 - session.game.bad_coins_hit)
                    }
                }
            };
            
            // Check if game is over
            if !session.game.game_active {
                // Award final rewards
                let final_rewards = calculate_game_rewards(&session.game);
                let mut player = get_or_create_player(&pool, user).await.unwrap();
                player.coins += final_rewards.0;
                player.gold += final_rewards.1;
                player.gems += final_rewards.2;
                update_player(&pool, &player).await.unwrap();
                
                message.push_str(&format!(
                    "\n\n🎉 Game Over! Final Rewards:\n💰 {} coins\n🪙 {} gold\n💎 {} gems",
                    final_rewards.0, final_rewards.1, final_rewards.2
                ));
                
                // Remove game session - Fixed: proper key type handling
                games.remove(&(user.id.0 as i64));
                bot.send_message(chat_id, message).await?;
                return Ok(());
            }
            
            // Spawn new coin occasionally
            if rand::thread_rng().gen::<f32>() < session.game.get_coin_spawn_rate() {
                session.spawn_coin();
            }
            
            message.push_str("\n\n");
            message.push_str(&session.render_game_board());
            bot.send_message(chat_id, message).await?;
        } else {
            bot.send_message(chat_id, "❌ No coin at that position! Try again.").await?;
        }
    } else {
        bot.send_message(chat_id, "❌ No active game found. Start a new game with /falling_coins").await?;
    }
    
    Ok(())
}

fn calculate_game_rewards(game: &FallingCoinsGame) -> (i64, i64, i64) {
    let base_coins = game.score as i64;
    let gold = (game.coins_collected / 5) as i64; // 1 gold per 5 coins collected
    let gems = (game.level - 1) as i64; // 1 gem per level reached (minus starting level)
    
    (base_coins, gold, gems)
}

async fn handle_game_status(
    bot: Bot,
    user: &teloxide::types::User,
    chat_id: ChatId,
) -> ResponseResult<()> {
    // Fixed: implemented the missing function inline
    let status_message = {
        let games = GAME_STATE.lock().await;
        if let Some(session) = games.get(&(user.id.0 as i64)) {
            if session.game.game_active {
                format!(
                    "🎮 Game Status:\n\
                     📊 Score: {}\n\
                     🎯 Level: {}\n\
                     💰 Coins Collected: {}\n\
                     💣 Bad Coins Hit: {}/3\n\
                     ⏰ Time Remaining: {} seconds\n\n{}",
                    session.game.score,
                    session.game.level,
                    session.game.coins_collected,
                    session.game.bad_coins_hit,
                    60 - session.game.start_time.elapsed().as_secs().min(60),
                    session.render_game_board()
                )
            } else {
                "❌ No active game. Use /falling_coins to start a new game!".to_string()
            }
        } else {
            "❌ No active game found. Use /falling_coins to start a new game!".to_string()
        }
    };
    
    bot.send_message(chat_id, status_message).await?;
    Ok(())
}