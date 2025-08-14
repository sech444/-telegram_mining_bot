use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use num_format::{Locale, ToFormattedString};

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Player {
    pub user_id: i64,
    pub username: Option<String>,
    pub coins: i64,
    pub gold: i64,
    pub gems: i64,
    pub energy: i32,
    pub max_energy: i32,
    pub last_mine_time: Option<DateTime<Utc>>,
    pub pickaxe_level: i32,
    pub drill_level: i32,
    pub mining_count: i32,
    pub last_energy_refill: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct InventoryItem {
    pub user_id: i64,
    pub item_id: i32,
    pub quantity: i32,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Item {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub price: i64,
    pub effect: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Achievement {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub reward: i64,
    pub condition: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PlayerAchievement {
    pub user_id: i64,
    pub achievement_id: i32,
    pub achieved_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TradeOffer {
    pub id: i32,
    pub from_user_id: i64,
    pub to_user_id: i64,
    pub offer_coins: i64,
    pub offer_gold: i64,
    pub offer_gems: i64,
    pub request_coins: i64,
    pub request_gold: i64,
    pub request_gems: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Event {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub modifier: f32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct FallingCoinsGame {
    pub user_id: i64,
    pub score: i32,
    pub level: i32,
    pub coins_collected: i32,
    pub bad_coins_hit: i32,
    pub game_active: bool,
    pub started_at: DateTime<Utc>,
    pub last_action: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct GameCoin {
    pub id: u32,
    pub coin_type: CoinType,
    pub position: u32, // 1-5 for columns
    pub value: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CoinType {
    Good,
    Bad,
    Bonus,
    Gem,
}

impl FallingCoinsGame {
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            score: 0,
            level: 1,
            coins_collected: 0,
            bad_coins_hit: 0,
            game_active: true,
            started_at: Utc::now(),
            last_action: Utc::now(),
        }
    }
    
    pub fn get_speed_multiplier(&self) -> f32 {
        1.0 + (self.level as f32 * 0.2)
    }
    
    pub fn get_coin_spawn_rate(&self) -> f32 {
        0.3 + (self.level as f32 * 0.1)
    }
    
    pub fn is_expired(&self) -> bool {
        let now = Utc::now();
        (now - self.last_action).num_seconds() > 30 // Game expires after 30 seconds of inactivity
    }
}

impl GameCoin {
    pub fn get_emoji(&self) -> &'static str {
        match self.coin_type {
            CoinType::Good => "💰",
            CoinType::Bad => "💣",
            CoinType::Bonus => "🌟",
            CoinType::Gem => "💎",
        }
    }
    
    pub fn get_value(&self) -> i64 {
        match self.coin_type {
            CoinType::Good => self.value,
            CoinType::Bad => 0,
            CoinType::Bonus => self.value * 2,
            CoinType::Gem => 1, // Gems are worth 1 gem
        }
    }
}

impl Player {
    pub fn new(user_id: i64, username: Option<String>) -> Self {
        Self {
            user_id,
            username,
            coins: 100,
            gold: 0,
            gems: 0,
            energy: 100,
            max_energy: 100,
            last_mine_time: None,
            pickaxe_level: 1,
            drill_level: 0,
            mining_count: 0,
            last_energy_refill: Some(Utc::now()),
        }
    }
    
    pub fn calculate_mine_reward(&self) -> (i64, i64, i64) {
        let base_coins = 10;
        let coins = base_coins * self.pickaxe_level as i64;
        
        let base_gold = 1;
        let gold = base_gold * (self.pickaxe_level / 5).max(1) as i64;
        
        let gems = if rand::random::<f32>() < 0.05 { 1 } else { 0 };
        
        (coins, gold, gems)
    }
    
    pub fn calculate_base_mine_reward(&self) -> (i64, i64) {
        let base_coins = 10;
        let coins = base_coins * self.pickaxe_level as i64;
        
        let base_gold = 1;
        let gold = base_gold * (self.pickaxe_level / 5).max(1) as i64;
        
        (coins, gold)
    }
    
    pub fn can_mine(&self) -> bool {
        self.energy >= 10
    }
    
    pub fn format_resources(&self) -> String {
        format!(
            "💰 Coins: {}\n🪙 Gold: {}\n💎 Gems: {}\n⚡ Energy: {}/{}",
            self.coins.to_formatted_string(&Locale::en),
            self.gold.to_formatted_string(&Locale::en),
            self.gems.to_formatted_string(&Locale::en),
            self.energy,
            self.max_energy
        )
    }
}