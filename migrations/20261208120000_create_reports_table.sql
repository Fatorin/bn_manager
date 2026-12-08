CREATE TABLE reports
(
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    reporter_discord_id TEXT    NOT NULL,
    reporter_username   TEXT    NOT NULL,
    reported_username   TEXT    NOT NULL,
    game_name           TEXT    NOT NULL,
    game_bot            TEXT    NOT NULL,
    game_started_at     INTEGER NOT NULL,
    game_players        TEXT    NOT NULL,
    reason              TEXT    NOT NULL,
    comment             TEXT    NOT NULL,
    channel_message_id  TEXT,
    created_at          INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE INDEX idx_reports_reporter_discord_id ON reports (reporter_discord_id);
CREATE INDEX idx_reports_reported_username ON reports (reported_username);
