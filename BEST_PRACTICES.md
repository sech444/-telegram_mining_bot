# 📘 Project Best Practices

## 1. Project Purpose
This is a Telegram mining bot built in Rust that simulates a resource collection game. Users can mine coins, gold, and gems, upgrade tools, trade with other players, unlock achievements, and participate in time-limited events. The bot uses SQLite for persistence and the Teloxide framework for Telegram API integration.

## 2. Project Structure
```
src/
├── main.rs          # Application entry point, bot initialization, and dispatcher setup
├── commands.rs      # Telegram command handlers and user interaction logic
├── database.rs      # Database operations and SQL queries using SQLx
├── models.rs        # Data structures and business logic methods
├── game.rs          # Core game mechanics (mining, upgrades, leaderboards)
├── events.rs        # Event system for time-limited bonuses
└── test.rs          # Unit and integration tests

migrations/          # SQLx database migrations
├── 0001_initial.sql # Database schema and initial data

.env                 # Environment variables (bot token)
Cargo.toml          # Rust dependencies and project metadata
```

**Key Directory Roles:**
- `src/` - All Rust source code organized by domain responsibility
- `migrations/` - Database schema evolution using SQLx migrations
- Root level contains configuration files and documentation

## 3. Test Strategy
- **Framework**: Built-in Rust testing with `tokio::test` for async tests
- **Database Testing**: Uses in-memory SQLite (`:memory:`) for isolated test environments
- **Test Organization**: Tests are in `src/test.rs` with descriptive function names
- **Testing Philosophy**: 
  - Focus on integration tests that verify database operations
  - Test core game mechanics like mining and player creation
  - Mock Telegram users using `teloxide::types::User` structs
  - Always run migrations in test setup to ensure schema consistency

## 4. Code Style
- **Async/Await**: Consistent use of async functions with proper error handling using `anyhow::Result`
- **Error Handling**: Use `anyhow` for application errors, `sqlx::Error` for database operations
- **Naming Conventions**:
  - Functions: `snake_case` (e.g., `get_or_create_player`, `handle_mine`)
  - Structs: `PascalCase` (e.g., `Player`, `TradeOffer`)
  - Database fields: `snake_case` matching SQL conventions
  - Files: `snake_case.rs` (e.g., `commands.rs`, `database.rs`)
- **Documentation**: Use doc comments (`///`) for public functions and structs
- **Imports**: Group imports by crate (std, external, internal) with clear separation

## 5. Common Patterns
- **Database Operations**: All database functions return `anyhow::Result<T>` and use SQLx query macros
- **Player State Management**: Always use `get_or_create_player` to ensure player exists before operations
- **Resource Formatting**: Use `num_format` crate for user-friendly number display
- **Command Handlers**: Follow pattern: validate input → get/update player → perform operation → send response
- **Transaction Safety**: Use database transactions for multi-step operations (e.g., trading)
- **Model Methods**: Business logic methods on structs (e.g., `Player::can_mine()`, `Player::calculate_mine_reward()`)

## 6. Do's and Don'ts

### ✅ Do's
- Always validate user input and check resource availability before operations
- Use database transactions for operations that modify multiple records
- Handle both success and error cases in command handlers
- Format numbers with thousands separators for user display
- Use proper SQL parameter binding to prevent injection
- Include comprehensive error messages for user feedback
- Test database operations with in-memory SQLite

### ❌ Don'ts
- Don't perform database operations without proper error handling
- Don't hardcode user IDs or resource values in business logic
- Don't forget to update player state after successful operations
- Don't use string concatenation for SQL queries (use parameter binding)
- Don't ignore energy constraints in mining operations
- Don't expose internal error details to users via bot messages

## 7. Tools & Dependencies
- **Core Framework**: `teloxide` (0.12) - Telegram bot framework with macros
- **Database**: `sqlx` (0.6) - Async SQL toolkit with compile-time query checking
- **Async Runtime**: `tokio` (1.0) - Full async runtime features
- **Serialization**: `serde` (1.0) - JSON serialization with derive macros
- **Time Handling**: `chrono` (0.4) - DateTime operations with serde support
- **Number Formatting**: `num-format` (0.4) - Locale-aware number display
- **Error Handling**: `anyhow` (1.0) - Flexible error handling
- **Environment**: `dotenv` (0.15) - Environment variable loading
- **Logging**: `pretty_env_logger` (0.5) - Structured logging output

**Setup Instructions:**
1. Install Rust toolchain
2. Create `.env` file with `TELOXIDE_TOKEN=your_bot_token`
3. Run `cargo run` - migrations apply automatically on startup

## 8. Other Notes
- **Database Migrations**: Automatically applied on startup, no manual intervention needed
- **Energy System**: Mining consumes 10 energy, players start with 100/100 energy
- **Achievement System**: Achievements are checked after each mining operation
- **Event Modifiers**: Applied to mining rewards when active events exist
- **Leaderboards**: Support sorting by any numeric player field (coins, gold, gems)
- **Trading**: Requires validation of both sender and receiver resource availability
- **Bot Token Security**: Never commit `.env` file, use environment variables in production
- **SQLite File**: `mining_bot.db` persists in project root, backup regularly for production
- **Command Pattern**: All bot commands follow enum-based dispatch pattern with teloxide macros