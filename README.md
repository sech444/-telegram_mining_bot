# Telegram Mining Bot 🤖⛏️

A feature-rich Telegram bot that simulates a mining game where users can mine resources, upgrade tools, trade with other players, and unlock achievements.

## Features ✨

### Core Gameplay
- **Mining System**: Mine coins, gold, and gems with energy-based mechanics
- **Tool Upgrades**: Upgrade pickaxes and drills to increase mining efficiency
- **Energy System**: Limited energy that regenerates over time with manual refill options
- **Resource Management**: Collect and manage coins, gold, and gems

### Social Features
- **Trading System**: Trade resources with other players
- **Leaderboards**: Compete with other players across different resource categories
- **Achievements**: Unlock achievements for various milestones

### Advanced Features
- **Events System**: Participate in time-limited events with bonus rewards
- **Inventory Management**: Store and manage items
- **Shop System**: Purchase items to enhance gameplay
- **Treasure System**: Random treasure chests for bonus rewards

## Commands 📋

| Command | Description |
|---------|-------------|
| `/help` | Display all available commands |
| `/mine` | Mine resources (costs energy) |
| `/balance` | Check your current resources |
| `/upgrade` | View upgrade options for tools |
| `/stats` | Display detailed player statistics |
| `/leaderboard` | View top players by resource type |
| `/inventory` | Check your item inventory |
| `/shop` | Browse available items for purchase |
| `/trade` | Trade resources with other players |
| `/events` | View active events and bonuses |
| `/refill` | Restore energy (4-hour cooldown) |
| `/achievements` | View available achievements |

## Installation & Setup 🚀

### Prerequisites
- Rust (latest stable version)
- SQLite3
- A Telegram Bot Token from [@BotFather](https://t.me/botfather)

### Installation Steps

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd telegram_mining_bot
   ```

2. **Set up environment variables**
   ```bash
   cp .env.example .env
   # Edit .env and add your bot token
   TELOXIDE_TOKEN=your_bot_token_here
   ```

3. **Install dependencies and run**
   ```bash
   cargo build --release
   cargo run
   ```

### Environment Configuration

Create a `.env` file in the project root:
```env
TELOXIDE_TOKEN=your_telegram_bot_token
RUST_LOG=info
```

## Database Schema 🗄️

The bot uses SQLite with the following main tables:

- **players**: User profiles, resources, and tool levels
- **inventory**: Player item storage
- **achievements**: Achievement definitions and player progress
- **trade_offers**: Player-to-player trading system
- **events**: Time-limited bonus events
- **items**: Shop items and their effects

## Game Mechanics 🎮

### Mining System
- Each mining operation consumes energy
- Higher tool levels increase resource yields
- Random chance for treasure chests with bonus rewards
- Event modifiers can boost rewards during special events

### Energy System
- Players start with 100 energy (max capacity)
- Mining consumes energy based on tool efficiency
- Energy can be refilled manually every 4 hours
- Max energy can be increased through shop purchases

### Upgrade System
- **Pickaxe**: Increases base mining efficiency
- **Drill**: Provides additional mining power
- Upgrade costs scale with current level

### Trading System
- Players can create trade offers specifying resources to give and receive
- Trades must be accepted by the recipient
- All trades are validated to ensure players have sufficient resources

### Achievement System
- Unlock achievements for various milestones
- Achievements provide coin rewards
- Examples: First mine, reaching certain mining counts, tool upgrades

## Project Structure 📁

```
telegram_mining_bot/
├── src/
│   ├── main.rs          # Application entry point
│   ├── commands.rs      # Bot command handlers
│   ├── database.rs      # Database operations
│   ├── models.rs        # Data structures
│   ├── game.rs          # Game logic and mechanics
│   ├── events.rs        # Event system
│   └── test.rs          # Unit tests
├── migrations/
│   └── 0001_initial.sql # Database schema
├── Cargo.toml           # Rust dependencies
├── .env                 # Environment variables
└── README.md           # This file
```

## Dependencies 📦

- **teloxide**: Telegram bot framework
- **sqlx**: Async SQL toolkit with SQLite support
- **tokio**: Async runtime
- **serde**: Serialization framework
- **chrono**: Date and time handling
- **rand**: Random number generation
- **num-format**: Number formatting for display

## Development 🛠️

### Running Tests
```bash
cargo test
```

### Database Migrations
Migrations are automatically applied on startup. The database file `mining_bot.db` will be created in the project root.

### Logging
The bot uses `pretty_env_logger` for logging. Set the `RUST_LOG` environment variable to control log levels:
```bash
RUST_LOG=debug cargo run
```

## Contributing 🤝

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License 📄

This project is open source. Please check the license file for details.

## Support 💬

For questions, issues, or feature requests, please open an issue on the repository.

---

**Happy Mining!** ⛏️💎