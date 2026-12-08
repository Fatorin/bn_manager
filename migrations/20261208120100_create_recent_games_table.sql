CREATE TABLE recent_games
(
    id         INTEGER PRIMARY KEY,
    bot        TEXT    NOT NULL,
    name       TEXT    NOT NULL,
    created_at INTEGER NOT NULL,
    started_at INTEGER NOT NULL,
    players    TEXT    NOT NULL,
    first_seen INTEGER NOT NULL,
    last_seen  INTEGER NOT NULL
);

CREATE INDEX idx_recent_games_last_seen ON recent_games (last_seen);
