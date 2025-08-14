// use crate::models::*;
// use crate::database::*;
// use chrono::Utc;
// use rand::Rng;
// use sqlx::SqlitePool;
// use std::collections::HashMap;
// use tokio::sync::Mutex;
// use std::sync::Arc;
// use once_cell::sync::Lazy;

// // Global game state storage (in production, this should be in Redis or similar)
// pub type GameState = Arc<Mutex<HashMap<i64, GameSession>>>;

// // Global static game state
// static GAME_STATE: Lazy<GameState> = Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));

// pub fn get_game_state() -> &'static GameState {
//     &GAME_STATE
// }

// #[derive(Debug)]
// pub struct GameSession {
//     pub game: FallingCoinsGame,
//     pub active_coins: Vec<GameCoin>,
//     pub next_coin_id: u32,
// }

// impl GameSession {
//     pub fn new(user_id: i64) -> Self {
//         Self {
//             game: FallingCoinsGame::new(user_id),
//             active_coins: Vec::new(),
//             next_coin_id: 1,
//         }
//     }
    
//     pub fn spawn_coin(&mut self) -> GameCoin {
//         let mut rng = rand::thread_rng();
        
//         // Determine coin type based on probability
//         let coin_type = match rng.gen_range(0..100) {
//             0..=60 => CoinType::Good,      // 60% good coins
//             61..=75 => CoinType::Bad,      // 15% bad coins
//             76..=90 => CoinType::Bonus,    // 15% bonus coins
//             91..=99 => CoinType::Gem,      // 9% gem coins
//             _ => CoinType::Good,
//         };
        
//         let value = match coin_type {
//             CoinType::Good => rng.gen_range(5..=20) * self.game.level as i64,
//             CoinType::Bonus => rng.gen_range(10..=30) * self.game.level as i64,
//             CoinType::Bad => 0,
//             CoinType::Gem => 1,
//         };
        
//         let coin = GameCoin {
//             id: self.next_coin_id,
//             coin_type,
//             position: rng.gen_range(1..=5), // 5 columns
//             value,
//             created_at: Utc::now(),
//         };
        
//         self.next_coin_id += 1;
//         self.active_coins.push(coin.clone());
//         coin
//     }
    
//     pub fn remove_expired_coins(&mut self) {
//         let now = Utc::now();
//         self.active_coins.retain(|coin| {
//             (now - coin.created_at).num_seconds() < 8 // Coins fall for 8 seconds
//         });
//     }
    
//     pub fn tap_coin(&mut self, position: u32) -> Option<GameCoin> {
//         if let Some(index) = self.active_coins.iter().position(|coin| coin.position == position) {
//             let coin = self.active_coins.remove(index);
//             self.game.last_action = Utc::now();
            
//             match coin.coin_type {
//                 CoinType::Good | CoinType::Bonus => {
//                     self.game.coins_collected += 1;
//                     self.game.score += coin.value as i32;
//                 }
//                 CoinType::Gem => {
//                     self.game.coins_collected += 1;
//                     self.game.score += 50; // Gems give bonus score
//                 }
//                 CoinType::Bad => {
//                     self.game.bad_coins_hit += 1;
//                     if self.game.bad_coins_hit >= 3 {
//                         self.game.game_active = false; // Game over after 3 bad coins
//                     }
//                 }
//             }
            
//             // Level up every 10 coins collected
//             if self.game.coins_collected > 0 && self.game.coins_collected % 10 == 0 {
//                 self.game.level += 1;
//             }
            
//             Some(coin)
//         } else {
//             None
//         }
//     }
    
//     pub fn render_game_board(&self) -> String {
//         let mut board = String::new();
//         board.push_str(&format!("🎮 Falling Coins Game - Level {} 🎮\n", self.game.level));
//         board.push_str(&format!("Score: {} | Collected: {} | Lives: {}/3\n\n", 
//             self.game.score, self.game.coins_collected, 3 - self.game.bad_coins_hit));
        
//         // Create 5x4 grid
//         let mut grid = vec![vec!["⬜"; 5]; 4];
        
//         // Place coins on the grid based on their age (falling effect)
//         for coin in &self.active_coins {
//             let age_seconds = (Utc::now() - coin.created_at).num_seconds();
//             let row = ((age_seconds as f32 * self.game.get_speed_multiplier()) / 2.0) as usize;
            
//             if row < 4 {
//                 let col = (coin.position - 1) as usize;
//                 if col < 5 {
//                     grid[row][col] = coin.get_emoji();
//                 }
//             }
//         }
        
//         // Render the grid
//         for row in grid {
//             for cell in row {
//                 board.push_str(cell);
//             }
//             board.push('\n');
//         }
        
//         board.push_str("\n1️⃣2️⃣3️⃣4️⃣5️⃣\n");
//         board.push_str("Tap the numbers to catch coins!\n");
//         board.push_str("💰 Good coins | 💣 Bad coins (avoid!) | 🌟 Bonus | 💎 Gems");
        
//         board
//     }
// }

// pub async fn start_falling_coins_game(
//     pool: &SqlitePool,
//     user_id: i64,
// ) -> anyhow::Result<String> {
//     let player = get_or_create_player_by_id(pool, user_id).await?;
    
//     // Check if player has enough energy
//     if player.energy < 20 {
//         return Ok("⛔ You need at least 20 energy to play the falling coins game! Use /refill to restore energy.".to_string());
//     }
    
//     // Create new game session
//     let session = GameSession::new(user_id);
//     let board = session.render_game_board();
    
//     // Store game session
//     {
//         let mut games = GAME_STATE.lock().await;
//         games.insert(user_id, session);
//     }
    
//     // Deduct energy
//     let mut updated_player = player;
//     updated_player.energy -= 20;
//     update_player(pool, &updated_player).await?;
    
//     Ok(format!("{}\n\n⚡ Energy consumed: 20", board))
// }

// pub async fn tap_falling_coin(
//     pool: &SqlitePool,
//     user_id: i64,
//     position: u32,
// ) -> anyhow::Result<String> {
//     let mut games = GAME_STATE.lock().await;
    
//     if let Some(session) = games.get_mut(&user_id) {
//         if !session.game.game_active {
//             return Ok("❌ Game is not active. Start a new game with /falling_coins".to_string());
//         }
        
//         if session.game.is_expired() {
//             session.game.game_active = false;
//             return Ok("⏰ Game expired due to inactivity. Start a new game with /falling_coins".to_string());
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
//                 let mut player = get_or_create_player_by_id(pool, user_id).await?;
//                 player.coins += final_rewards.0;
//                 player.gold += final_rewards.1;
//                 player.gems += final_rewards.2;
//                 update_player(pool, &player).await?;
                
//                 message.push_str(&format!(
//                     "\n\n🎉 Game Over! Final Rewards:\n💰 {} coins\n🪙 {} gold\n💎 {} gems",
//                     final_rewards.0, final_rewards.1, final_rewards.2
//                 ));
                
//                 // Remove game session
//                 games.remove(&user_id);
//                 return Ok(message);
//             }
            
//             // Spawn new coin occasionally
//             if rand::thread_rng().gen::<f32>() < session.game.get_coin_spawn_rate() {
//                 session.spawn_coin();
//             }
            
//             message.push_str("\n\n");
//             message.push_str(&session.render_game_board());
//             Ok(message)
//         } else {
//             Ok("❌ No coin at that position! Try again.".to_string())
//         }
//     } else {
//         Ok("❌ No active game found. Start a new game with /falling_coins".to_string())
//     }
// }

// pub async fn get_game_status(user_id: i64) -> anyhow::Result<String> {
//     let mut games = GAME_STATE.lock().await;
    
//     if let Some(session) = games.get_mut(&user_id) {
//         if !session.game.game_active || session.game.is_expired() {
//             games.remove(&user_id);
//             return Ok("❌ No active game. Start a new game with /falling_coins".to_string());
//         }
        
//         // Remove expired coins and spawn new ones
//         session.remove_expired_coins();
//         if rand::thread_rng().gen::<f32>() < session.game.get_coin_spawn_rate() {
//             session.spawn_coin();
//         }
        
//         Ok(session.render_game_board())
//     } else {
//         Ok("❌ No active game. Start a new game with /falling_coins".to_string())
//     }
// }

// fn calculate_game_rewards(game: &FallingCoinsGame) -> (i64, i64, i64) {
//     let base_coins = game.score as i64;
//     let gold = (game.coins_collected / 5) as i64; // 1 gold per 5 coins collected
//     let gems = (game.level - 1) as i64; // 1 gem per level reached (minus starting level)
    
//     (base_coins, gold, gems)
// }

// // Helper function to get player by ID
// async fn get_or_create_player_by_id(pool: &SqlitePool, user_id: i64) -> anyhow::Result<Player> {
//     let player = sqlx::query_as::<_, Player>(
//         "SELECT user_id, username, coins, gold, gems, energy, max_energy, 
//          last_mine_time, pickaxe_level, drill_level, mining_count, last_energy_refill 
//          FROM players WHERE user_id = ?"
//     )
//     .bind(user_id)
//     .fetch_optional(pool)
//     .await?;

//     match player {
//         Some(p) => Ok(p),
//         None => {
//             // Create a basic player if not found
//             let new_player = Player::new(user_id, None);
            
//             sqlx::query(
//                 "INSERT INTO players 
//                 (user_id, username, coins, gold, gems, energy, max_energy, 
//                  last_mine_time, pickaxe_level, drill_level, mining_count, last_energy_refill) 
//                  VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
//             )
//             .bind(new_player.user_id)
//             .bind(&new_player.username)
//             .bind(new_player.coins)
//             .bind(new_player.gold)
//             .bind(new_player.gems)
//             .bind(new_player.energy)
//             .bind(new_player.max_energy)
//             .bind(new_player.last_mine_time)
//             .bind(new_player.pickaxe_level)
//             .bind(new_player.drill_level)
//             .bind(new_player.mining_count)
//             .bind(new_player.last_energy_refill)
//             .execute(pool)
//             .await?;
            
//             Ok(new_player)
//         }
//     }
// }

use chrono::Utc;
use rand::Rng;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tokio::sync::Mutex;
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CoinType {
    Good,
    Bad,
    Bonus,
    Gem,
}

#[derive(Debug, Clone)]
pub struct GameCoin {
    pub id: u32,
    pub coin_type: CoinType,
    pub position: u32, // 1-5
    pub value: i64,
    pub created_at: chrono::DateTime<Utc>,
}

impl GameCoin {
    pub fn get_emoji(&self) -> &str {
        match self.coin_type {
            CoinType::Good => "💰",
            CoinType::Bad => "💣",
            CoinType::Bonus => "🌟",
            CoinType::Gem => "💎",
        }
    }
}

#[derive(Debug)]
pub struct FallingCoinsGame {
    pub user_id: i64,
    pub score: i32,
    pub coins_collected: i32,
    pub bad_coins_hit: i32,
    pub level: i32,
    pub game_active: bool,
    pub last_action: chrono::DateTime<Utc>,
    pub start_time: Instant,  // Add this line,
}

impl FallingCoinsGame {
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            score: 0,
            coins_collected: 0,
            bad_coins_hit: 0,
            level: 1,
            game_active: true,
            last_action: Utc::now(),
            start_time: Instant::now(),  // Add this line
        }
    }
    
    pub fn get_speed_multiplier(&self) -> f32 {
        1.0 + (self.level as f32 * 0.1)
    }
    
    pub fn get_coin_spawn_rate(&self) -> f32 {
        0.3 + (self.level as f32 * 0.02)
    }
    
    pub fn is_expired(&self) -> bool {
        (Utc::now() - self.last_action).num_seconds() > 30 // 30 seconds of inactivity
    }
}

pub type GameState = Arc<Mutex<HashMap<i64, GameSession>>>;

#[derive(Debug)]
pub struct GameSession {
    pub game: FallingCoinsGame,
    pub active_coins: Vec<GameCoin>,
    pub next_coin_id: u32,
}

impl GameSession {
    pub fn new(user_id: i64) -> Self {
        Self {
            game: FallingCoinsGame::new(user_id),
            active_coins: Vec::new(),
            next_coin_id: 1,
        }
    }
    
    pub fn spawn_coin(&mut self) -> GameCoin {
        let mut rng = rand::thread_rng();
        
        // Determine coin type based on probability
        let coin_type = match rng.gen_range(0..100) {
            0..=60 => CoinType::Good,      // 60% good coins
            61..=75 => CoinType::Bad,      // 15% bad coins
            76..=90 => CoinType::Bonus,    // 15% bonus coins
            91..=99 => CoinType::Gem,      // 9% gem coins
            _ => CoinType::Good,
        };
        
        let value = match coin_type {
            CoinType::Good => rng.gen_range(5..=20) * self.game.level as i64,
            CoinType::Bonus => rng.gen_range(10..=30) * self.game.level as i64,
            CoinType::Bad => 0,
            CoinType::Gem => 1,
        };
        
        let coin = GameCoin {
            id: self.next_coin_id,
            coin_type,
            position: rng.gen_range(1..=5), // 5 columns
            value,
            created_at: Utc::now(),
        };
        
        self.next_coin_id += 1;
        self.active_coins.push(coin.clone());
        coin
    }
    
    pub fn remove_expired_coins(&mut self) {
        let now = Utc::now();
        self.active_coins.retain(|coin| {
            (now - coin.created_at).num_seconds() < 8 // Coins fall for 8 seconds
        });
    }
    
    pub fn tap_coin(&mut self, position: u32) -> Option<GameCoin> {
        if let Some(index) = self.active_coins.iter().position(|coin| coin.position == position) {
            let coin = self.active_coins.remove(index);
            self.game.last_action = Utc::now();
            
            match coin.coin_type {
                CoinType::Good | CoinType::Bonus => {
                    self.game.coins_collected += 1;
                    self.game.score += coin.value as i32;
                }
                CoinType::Gem => {
                    self.game.coins_collected += 1;
                    self.game.score += 50; // Gems give bonus score
                }
                CoinType::Bad => {
                    self.game.bad_coins_hit += 1;
                    if self.game.bad_coins_hit >= 3 {
                        self.game.game_active = false; // Game over after 3 bad coins
                    }
                }
            }
            
            // Level up every 10 coins collected
            if self.game.coins_collected > 0 && self.game.coins_collected % 10 == 0 {
                self.game.level += 1;
            }
            
            Some(coin)
        } else {
            None
        }
    }
    
    pub fn render_game_board(&self) -> String {
        let mut board = String::new();
        board.push_str(&format!("🎮 Falling Coins Game - Level {} 🎮\n", self.game.level));
        board.push_str(&format!("Score: {} | Collected: {} | Lives: {}/3\n\n", 
            self.game.score, self.game.coins_collected, 3 - self.game.bad_coins_hit));
        
        // Create 5x4 grid
        let mut grid = vec![vec!["⬜"; 5]; 4];
        
        // Place coins on the grid based on their age (falling effect)
        for coin in &self.active_coins {
            let age_seconds = (Utc::now() - coin.created_at).num_seconds();
            let row = ((age_seconds as f32 * self.game.get_speed_multiplier()) / 2.0) as usize;
            
            if row < 4 {
                let col = (coin.position - 1) as usize;
                if col < 5 {
                    grid[row][col] = coin.get_emoji();
                }
            }
        }
        
        // Render the grid
        for row in grid {
            for cell in row {
                board.push_str(cell);
            }
            board.push('\n');
        }
        
        board.push_str("\n1️⃣2️⃣3️⃣4️⃣5️⃣\n");
        board.push_str("Tap the numbers to catch coins!\n");
        board.push_str("💰 Good coins | 💣 Bad coins (avoid!) | 🌟 Bonus | 💎 Gems");
        
        board
    }
}