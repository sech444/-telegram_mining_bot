use sqlx::SqlitePool;
use chrono::{Utc, Duration};

pub async fn init_events(pool: &SqlitePool) -> anyhow::Result<()> {
    // Create default events if they don't exist
    let events = vec![
        (
            "Double Coins Weekend", 
            "Earn double coins from mining!", 
            2.0,
            Utc::now() + Duration::days(1),
            Utc::now() + Duration::days(3)
        ),
        (
            "Lucky Friday", 
            "Increased chance of finding gems!", 
            1.5,
            Utc::now() + Duration::days(5),
            Utc::now() + Duration::days(6)
        ),
    ];
    
    for (name, description, modifier, start_time, end_time) in events {
        let exists = sqlx::query(
            "SELECT 1 FROM events WHERE name = ?"
        )
        .bind(name)
        .fetch_optional(pool)
        .await?;
        
        if exists.is_none() {
            sqlx::query(
                "INSERT INTO events (name, description, modifier, start_time, end_time)
                 VALUES (?, ?, ?, ?, ?)"
            )
            .bind(name)
            .bind(description)
            .bind(modifier)
            .bind(start_time)
            .bind(end_time)
            .execute(pool)
            .await?;
        }
    }
    
    Ok(())
}

pub async fn apply_event_modifiers(pool: &SqlitePool, reward: (i64, i64, i64)) -> anyhow::Result<(i64, i64, i64)> {
    let events = super::database::get_active_events(pool).await?;
    let mut coins = reward.0;
    let mut gold = reward.1;
    let mut gems = reward.2;
    
    for event in events {
        coins = (coins as f32 * event.modifier) as i64;
        gold = (gold as f32 * event.modifier) as i64;
        gems = (gems as f32 * event.modifier) as i64;
    }
    
    Ok((coins, gold, gems))
}