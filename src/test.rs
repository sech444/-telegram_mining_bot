use crate::database::*;
use crate::game::*;
use sqlx::sqlite::SqlitePoolOptions;

#[tokio::test]
async fn test_player_creation() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(":memory:")
                .create_if_missing(true),
        )
        .await
        .expect("Failed to create test database");

    // Run migrations
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    // Create a mock user
    let user = teloxide::types::User {
        id: teloxide::types::UserId(12345),
        is_bot: false,
        first_name: "TestUser".to_string(),
        last_name: None,
        username: Some("testuser".to_string()),
        language_code: None,
        is_premium: false,
        added_to_attachment_menu: false,
    };

    // Test player creation
    let player = get_or_create_player(&pool, &user).await.unwrap();
    assert_eq!(player.user_id, 12345);
    assert_eq!(player.username, Some("testuser".to_string()));
    assert_eq!(player.coins, 100);
    assert_eq!(player.energy, 100);

    // Test mining
    let mut player = get_or_create_player(&pool, &user).await.unwrap();
    let result = mine(&pool, &mut player).await;
    assert!(result.is_ok());
    
    let (coins, gold, gems, _treasure) = result.unwrap();
    assert!(coins > 0);
    assert!(gold >= 0);
    assert!(gems >= 0);
    assert_eq!(player.energy, 90); // Should have consumed 10 energy
}

#[tokio::test]
async fn test_leaderboard() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(":memory:")
                .create_if_missing(true),
        )
        .await
        .expect("Failed to create test database");

    // Run migrations
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    // Create multiple test users
    for i in 1..=5 {
        let user = teloxide::types::User {
            id: teloxide::types::UserId(i),
            is_bot: false,
            first_name: format!("User{}", i),
            last_name: None,
            username: Some(format!("user{}", i)),
            language_code: None,
            is_premium: false,
            added_to_attachment_menu: false,
        };

        let mut player = get_or_create_player(&pool, &user).await.unwrap();
        player.coins = i as i64 * 100;
        update_player(&pool, &player).await.unwrap();
    }

    // Test leaderboard
    let leaderboard = get_leaderboard(&pool, "coins", 3).await.unwrap();
    assert_eq!(leaderboard.len(), 3);
    assert_eq!(leaderboard[0].coins, 500); // User 5 should be first
    assert_eq!(leaderboard[1].coins, 400); // User 4 should be second
    assert_eq!(leaderboard[2].coins, 300); // User 3 should be third
}