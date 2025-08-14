CREATE TABLE players (
    user_id INTEGER PRIMARY KEY,
    username TEXT,
    coins INTEGER NOT NULL DEFAULT 100,
    gold INTEGER NOT NULL DEFAULT 0,
    gems INTEGER NOT NULL DEFAULT 0,
    energy INTEGER NOT NULL DEFAULT 100,
    max_energy INTEGER NOT NULL DEFAULT 100,
    last_mine_time TEXT,
    pickaxe_level INTEGER NOT NULL DEFAULT 1,
    drill_level INTEGER NOT NULL DEFAULT 0,
    mining_count INTEGER NOT NULL DEFAULT 0,
    last_energy_refill TEXT
);

CREATE TABLE inventory (
    user_id INTEGER,
    item_id INTEGER,
    quantity INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, item_id)
);

CREATE TABLE items (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    price INTEGER NOT NULL,
    effect TEXT NOT NULL
);

CREATE TABLE achievements (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    reward INTEGER NOT NULL,
    condition TEXT NOT NULL
);

CREATE TABLE player_achievements (
    user_id INTEGER,
    achievement_id INTEGER,
    achieved_at TEXT NOT NULL,
    PRIMARY KEY (user_id, achievement_id)
);

CREATE TABLE trade_offers (
    id INTEGER PRIMARY KEY,
    from_user_id INTEGER NOT NULL,
    to_user_id INTEGER NOT NULL,
    offer_coins INTEGER NOT NULL,
    offer_gold INTEGER NOT NULL,
    offer_gems INTEGER NOT NULL,
    request_coins INTEGER NOT NULL,
    request_gold INTEGER NOT NULL,
    request_gems INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TEXT NOT NULL
);

CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    modifier REAL NOT NULL,
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL
);

-- Insert initial items
INSERT INTO items (id, name, description, price, effect) VALUES
(1, 'Energy Drink', 'Restores 50 energy', 500, 'energy_restore'),
(2, 'Super Charger', 'Permanently increases max energy by 10', 2000, 'max_energy_boost'),
(3, 'Gem Finder', 'Increases chance of finding gems', 5000, 'gem_boost');

-- Insert initial achievements
INSERT INTO achievements (id, name, description, reward, condition) VALUES
(1, 'First Mine', 'Complete your first mining operation', 500, 'first_mine'),
(2, 'Seasoned Miner', 'Mine 10 times', 1000, 'mine_10_times'),
(3, 'Expert Miner', 'Mine 50 times', 5000, 'mine_50_times'),
(4, 'Pickaxe Master', 'Upgrade pickaxe to level 5', 2500, 'pickaxe_level_5'),
(5, 'Drill Expert', 'Upgrade drill to level 3', 5000, 'drill_level_3');