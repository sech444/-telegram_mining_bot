use crate::models::*;
use chrono::Utc;
use rand::Rng;
use sqlx::SqlitePool;
use num_format::{Locale, ToFormattedString};

// Game balance constants
const ENERGY_COST_PER_MINE: i32 = 10;
const FATIGUE_THRESHOLD_SEVERE: i32 = 50;
const FATIGUE_THRESHOLD_HIGH: i32 = 30;
const FATIGUE_THRESHOLD_MEDIUM: i32 = 20;
const FATIGUE_THRESHOLD_LOW: i32 = 10;
const FATIGUE_FACTOR_SEVERE: f32 = 0.5;
const FATIGUE_FACTOR_HIGH: f32 = 0.7;
const FATIGUE_FACTOR_MEDIUM: f32 = 0.8;
const FATIGUE_FACTOR_LOW: f32 = 0.9;
const TREASURE_CHANCE_PERCENT: u32 = 5;
const TREASURE_MIN_VALUE: i64 = 100;
const TREASURE_MAX_VALUE: i64 = 500;
const ENERGY_REFILL_CHANCE_PERCENT: u32 = 15;
const MAX_RESOURCE_VALUE: i64 = i64::MAX / 2; // Prevent overflow
const PICKAXE_BASE_COST: i64 = 1000;
const DRILL_BASE_COST: i64 = 5000;
const LEADERBOARD_MAX_ENTRIES: usize = 50;

// Tool types enum for better type safety
#[derive(Debug, Clone, PartialEq)]
pub enum ToolType {
    Pickaxe,
    Drill,
}

impl ToolType {
    pub fn from_str(s: &str) -> Result<Self, GameError> {
        match s.to_lowercase().as_str() {
            "pickaxe" => Ok(ToolType::Pickaxe),
            "drill" => Ok(ToolType::Drill),
            _ => Err(GameError::InvalidToolType(s.to_string())),
        }
    }
}

// Custom error types for better error handling
#[derive(Debug, thiserror::Error)]
pub enum GameError {
    #[error("Not enough energy to mine (required: {required}, available: {available})")]
    InsufficientEnergy { required: i32, available: i32 },
    
    #[error("Not enough coins for upgrade (required: {required}, available: {available})")]
    InsufficientCoins { required: i64, available: i64 },
    
    #[error("Invalid tool type: {0}")]
    InvalidToolType(String),
    
    #[error("Resource limit exceeded")]
    ResourceLimitExceeded,
    
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}

pub async fn mine(pool: &SqlitePool, player: &mut Player) -> Result<(i64, i64, i64, bool), GameError> {
    // Check energy
    if !player.can_mine() {
        return Err(GameError::InsufficientEnergy {
            required: ENERGY_COST_PER_MINE,
            available: player.energy,
        });
    }
    
    // Apply mining fatigue
    let fatigue_factor = calculate_fatigue_factor(player.mining_count);
    
    // Calculate base reward (without randomization in model)
    let (base_coins, base_gold) = player.calculate_base_mine_reward();
    
    // Apply fatigue
    let actual_coins = (base_coins as f32 * fatigue_factor) as i64;
    let actual_gold = (base_gold as f32 * fatigue_factor) as i64;
    
    // Calculate gems with randomization here
    let gems = if rand::thread_rng().gen_range(0..100) < 5 { 1 } else { 0 };
    
    // Check for resource overflow before updating
    check_resource_limits(player, actual_coins, actual_gold, gems)?;
    
    // Update player state
    player.coins = player.coins.saturating_add(actual_coins);
    player.gold = player.gold.saturating_add(actual_gold);
    player.gems = player.gems.saturating_add(gems);
    player.energy -= ENERGY_COST_PER_MINE;
    player.last_mine_time = Some(Utc::now());
    player.mining_count = player.mining_count.saturating_add(1);
    
    // Check for treasure
    let found_treasure = rand::thread_rng().gen_range(0..100) < TREASURE_CHANCE_PERCENT;
    if found_treasure {
        let treasure_value = rand::thread_rng().gen_range(TREASURE_MIN_VALUE..=TREASURE_MAX_VALUE);
        if player.coins.saturating_add(treasure_value) <= MAX_RESOURCE_VALUE {
            player.coins = player.coins.saturating_add(treasure_value);
        }
    }
    
    // Check for energy refill
    if player.energy < ENERGY_COST_PER_MINE && rand::thread_rng().gen_range(0..100) < ENERGY_REFILL_CHANCE_PERCENT {
        player.energy = player.max_energy;
    }
    
    // Persist changes to database
    save_player_state(pool, player).await?;
    
    Ok((actual_coins, actual_gold, gems, found_treasure))
}

pub async fn upgrade_tool(pool: &SqlitePool, player: &mut Player, tool_type: &str) -> Result<(), GameError> {
    let tool = ToolType::from_str(tool_type)?;
    let cost = calculate_upgrade_cost(&tool, player);
    
    if player.coins < cost {
        return Err(GameError::InsufficientCoins {
            required: cost,
            available: player.coins,
        });
    }
    
    // Check for overflow before updating
    if player.coins < cost {
        return Err(GameError::InsufficientCoins {
            required: cost,
            available: player.coins,
        });
    }
    
    player.coins -= cost;
    
    match tool {
        ToolType::Pickaxe => player.pickaxe_level = player.pickaxe_level.saturating_add(1),
        ToolType::Drill => player.drill_level = player.drill_level.saturating_add(1),
    }
    
    // Persist changes to database
    save_player_state(pool, player).await?;
    
    Ok(())
}

pub fn format_leaderboard(players: Vec<Player>, resource: &str) -> String {
    let mut leaderboard = format!("���� Leaderboard - {} 🏆\n\n", resource);
    
    // Limit the number of entries to prevent performance issues
    let limited_players = players.into_iter().take(LEADERBOARD_MAX_ENTRIES);
    
    for (i, player) in limited_players.enumerate() {
        let value = match resource {
            "coins" => player.coins,
            "gold" => player.gold,
            "gems" => player.gems,
            _ => 0,
        };
        
        leaderboard.push_str(&format!(
            "{}. {}: {}\n",
            i + 1,
            player.username.as_deref().unwrap_or("Unknown"),
            value.to_formatted_string(&Locale::en)
        ));
    }
    
    leaderboard
}

// Helper functions

fn calculate_fatigue_factor(mining_count: i32) -> f32 {
    if mining_count > FATIGUE_THRESHOLD_SEVERE {
        FATIGUE_FACTOR_SEVERE
    } else if mining_count > FATIGUE_THRESHOLD_HIGH {
        FATIGUE_FACTOR_HIGH
    } else if mining_count > FATIGUE_THRESHOLD_MEDIUM {
        FATIGUE_FACTOR_MEDIUM
    } else if mining_count > FATIGUE_THRESHOLD_LOW {
        FATIGUE_FACTOR_LOW
    } else {
        1.0
    }
}

fn check_resource_limits(player: &Player, coins: i64, gold: i64, gems: i64) -> Result<(), GameError> {
    if player.coins.saturating_add(coins) > MAX_RESOURCE_VALUE ||
       player.gold.saturating_add(gold) > MAX_RESOURCE_VALUE ||
       player.gems.saturating_add(gems) > MAX_RESOURCE_VALUE {
        return Err(GameError::ResourceLimitExceeded);
    }
    Ok(())
}

pub fn calculate_upgrade_cost(tool: &ToolType, player: &Player) -> i64 {
    match tool {
        ToolType::Pickaxe => {
            // Exponential cost scaling for better balance
            let level = player.pickaxe_level as f64;
            (PICKAXE_BASE_COST as f64 * (1.5_f64.powf(level))) as i64
        }
        ToolType::Drill => {
            // Exponential cost scaling for better balance
            let level = player.drill_level as f64;
            (DRILL_BASE_COST as f64 * (1.8_f64.powf(level))) as i64
        }
    }
}

// async fn save_player_state(pool: &SqlitePool, player: &Player) -> Result<(), sqlx::Error> {
//     sqlx::query!(
//         r#"
//         UPDATE players 
//         SET coins = ?, gold = ?, gems = ?, energy = ?, last_mine_time = ?, 
//             mining_count = ?, pickaxe_level = ?, drill_level = ?
//         WHERE user_id = ?
//         "#,
//         player.coins,
//         player.gold,
//         player.gems,
//         player.energy,
//         player.last_mine_time,
//         player.mining_count,
//         player.pickaxe_level,
//         player.drill_level,
//         player.user_id
//     )
//     .execute(pool)
//     .await?;
    
//     Ok(())
// }

async fn save_player_state(pool: &SqlitePool, player: &Player) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE players 
        SET coins = ?, gold = ?, gems = ?, energy = ?, last_mine_time = ?, 
            mining_count = ?, pickaxe_level = ?, drill_level = ?
        WHERE user_id = ?
        "#,
    )
    .bind(player.coins)
    .bind(player.gold)
    .bind(player.gems)
    .bind(player.energy)
    .bind(player.last_mine_time)
    .bind(player.mining_count)
    .bind(player.pickaxe_level)
    .bind(player.drill_level)
    .bind(player.user_id)
    .execute(pool)
    .await?;
    
    Ok(())
}