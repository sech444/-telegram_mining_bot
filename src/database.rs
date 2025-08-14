use sqlx::{SqlitePool, Row};
use crate::models::*;
use teloxide::types::User;
use chrono::Utc;
use anyhow::Result;

// Player operations
pub async fn get_or_create_player(pool: &SqlitePool, user: &User) -> Result<Player> {
    let player = sqlx::query_as::<_, Player>(
        "SELECT user_id, username, coins, gold, gems, energy, max_energy, 
         last_mine_time, pickaxe_level, drill_level, mining_count, last_energy_refill 
         FROM players WHERE user_id = ?"
    )
    .bind(user.id.0 as i64)
    .fetch_optional(pool)
    .await?;

    match player {
        Some(p) => Ok(p),
        None => {
            let new_player = Player::new(
                user.id.0 as i64,
                user.username.clone(),
            );
            
            sqlx::query(
                "INSERT INTO players 
                (user_id, username, coins, gold, gems, energy, max_energy, 
                 last_mine_time, pickaxe_level, drill_level, mining_count, last_energy_refill) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(new_player.user_id)
            .bind(&new_player.username)
            .bind(new_player.coins)
            .bind(new_player.gold)
            .bind(new_player.gems)
            .bind(new_player.energy)
            .bind(new_player.max_energy)
            .bind(new_player.last_mine_time)
            .bind(new_player.pickaxe_level)
            .bind(new_player.drill_level)
            .bind(new_player.mining_count)
            .bind(new_player.last_energy_refill)
            .execute(pool)
            .await?;
            
            Ok(new_player)
        }
    }
}

pub async fn update_player(pool: &SqlitePool, player: &Player) -> Result<()> {
    sqlx::query(
        "UPDATE players SET 
         username = ?, 
         coins = ?, 
         gold = ?, 
         gems = ?,
         energy = ?,
         max_energy = ?,
         last_mine_time = ?, 
         pickaxe_level = ?,
         drill_level = ?,
         mining_count = ?,
         last_energy_refill = ?
         WHERE user_id = ?"
    )
    .bind(&player.username)
    .bind(player.coins)
    .bind(player.gold)
    .bind(player.gems)
    .bind(player.energy)
    .bind(player.max_energy)
    .bind(player.last_mine_time)
    .bind(player.pickaxe_level)
    .bind(player.drill_level)
    .bind(player.mining_count)
    .bind(player.last_energy_refill)
    .bind(player.user_id)
    .execute(pool)
    .await?;
    
    Ok(())
}

// Inventory operations
pub async fn get_inventory(pool: &SqlitePool, user_id: i64) -> Result<Vec<InventoryItem>> {
    let items = sqlx::query_as::<_, InventoryItem>(
        "SELECT user_id, item_id, quantity FROM inventory WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    
    Ok(items)
}

pub async fn add_to_inventory(pool: &SqlitePool, user_id: i64, item_id: i32, quantity: i32) -> Result<()> {
    sqlx::query(
        "INSERT INTO inventory (user_id, item_id, quantity)
         VALUES (?, ?, ?)
         ON CONFLICT(user_id, item_id) DO UPDATE SET quantity = quantity + ?"
    )
    .bind(user_id)
    .bind(item_id)
    .bind(quantity)
    .bind(quantity)
    .execute(pool)
    .await?;
    
    Ok(())
}

pub async fn use_item(pool: &SqlitePool, user_id: i64, item_id: i32) -> Result<()> {
    sqlx::query(
        "UPDATE inventory SET quantity = quantity - 1 
         WHERE user_id = ? AND item_id = ? AND quantity > 0"
    )
    .bind(user_id)
    .bind(item_id)
    .execute(pool)
    .await?;
    
    Ok(())
}

// Achievement operations
pub async fn check_achievements(pool: &SqlitePool, user_id: i64) -> Result<Vec<Achievement>> {
    let achievements = sqlx::query_as::<_, Achievement>(
        "SELECT a.id, a.name, a.description, a.reward, a.condition
         FROM achievements a
         WHERE NOT EXISTS (
             SELECT 1 FROM player_achievements pa 
             WHERE pa.user_id = ? AND pa.achievement_id = a.id
         )"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    
    Ok(achievements)
}

pub async fn unlock_achievement(pool: &SqlitePool, user_id: i64, achievement_id: i32) -> Result<()> {
    sqlx::query(
        "INSERT INTO player_achievements (user_id, achievement_id, achieved_at)
         VALUES (?, ?, ?)"
    )
    .bind(user_id)
    .bind(achievement_id)
    .bind(Utc::now())
    .execute(pool)
    .await?;
    
    Ok(())
}

// Trade operations
pub async fn create_trade_offer(
    pool: &SqlitePool,
    from_user_id: i64,
    to_user_id: i64,
    offer: (i64, i64, i64),
    request: (i64, i64, i64),
) -> Result<i32> {
    let result = sqlx::query(
        "INSERT INTO trade_offers 
        (from_user_id, to_user_id, offer_coins, offer_gold, offer_gems, 
         request_coins, request_gold, request_gems, status, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?)
         RETURNING id"
    )
    .bind(from_user_id)
    .bind(to_user_id)
    .bind(offer.0)
    .bind(offer.1)
    .bind(offer.2)
    .bind(request.0)
    .bind(request.1)
    .bind(request.2)
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;
    
    Ok(result.get("id"))
}

pub async fn get_trade_offer(pool: &SqlitePool, offer_id: i32) -> Result<TradeOffer> {
    let offer = sqlx::query_as::<_, TradeOffer>(
        "SELECT * FROM trade_offers WHERE id = ?"
    )
    .bind(offer_id)
    .fetch_one(pool)
    .await?;
    
    Ok(offer)
}

pub async fn accept_trade_offer(pool: &SqlitePool, offer_id: i32) -> Result<()> {
    let mut tx = pool.begin().await?;
    
    let offer = get_trade_offer(pool, offer_id).await?;
    
    // Update from user (sender)
    sqlx::query(
        "UPDATE players SET 
         coins = coins - ?, 
         gold = gold - ?, 
         gems = gems - ? 
         WHERE user_id = ?"
    )
    .bind(offer.offer_coins)
    .bind(offer.offer_gold)
    .bind(offer.offer_gems)
    .bind(offer.from_user_id)
    .execute(&mut *tx)
    .await?;
    
    sqlx::query(
        "UPDATE players SET 
         coins = coins + ?, 
         gold = gold + ?, 
         gems = gems + ? 
         WHERE user_id = ?"
    )
    .bind(offer.offer_coins)
    .bind(offer.offer_gold)
    .bind(offer.offer_gems)
    .bind(offer.to_user_id)
    .execute(&mut *tx)
    .await?;
    
    // Update to user (receiver)
    sqlx::query(
        "UPDATE players SET 
         coins = coins - ?, 
         gold = gold - ?, 
         gems = gems - ? 
         WHERE user_id = ?"
    )
    .bind(offer.request_coins)
    .bind(offer.request_gold)
    .bind(offer.request_gems)
    .bind(offer.to_user_id)
    .execute(&mut *tx)
    .await?;
    
    sqlx::query(
        "UPDATE players SET 
         coins = coins + ?, 
         gold = gold + ?, 
         gems = gems + ? 
         WHERE user_id = ?"
    )
    .bind(offer.request_coins)
    .bind(offer.request_gold)
    .bind(offer.request_gems)
    .bind(offer.from_user_id)
    .execute(&mut *tx)
    .await?;
    
    // Update trade status
    sqlx::query(
        "UPDATE trade_offers SET status = 'accepted' WHERE id = ?"
    )
    .bind(offer_id)
    .execute(&mut *tx)
    .await?;
    
    tx.commit().await?;
    Ok(())
}

// Event operations
pub async fn get_active_events(pool: &SqlitePool) -> Result<Vec<Event>> {
    let now = Utc::now();
    let events = sqlx::query_as::<_, Event>(
        "SELECT * FROM events WHERE start_time <= ? AND end_time >= ?"
    )
    .bind(now)
    .bind(now)
    .fetch_all(pool)
    .await?;
    
    Ok(events)
}

// Leaderboard operations
pub async fn get_leaderboard(pool: &SqlitePool, resource: &str, limit: i32) -> Result<Vec<Player>> {
    let query = format!(
        "SELECT user_id, username, coins, gold, gems, energy, max_energy, 
         last_mine_time, pickaxe_level, drill_level, mining_count, last_energy_refill
         FROM players ORDER BY {} DESC LIMIT ?",
        resource
    );
    
    let players = sqlx::query_as::<_, Player>(&query)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    
    Ok(players)
}