pub struct Report {
    pub id: i64,
    pub reporter_discord_id: String,
    pub reporter_username: String,
    pub reported_username: String,
    /// Room name, such as "Fate FTW(KR) #1".
    pub game_name: String,
    pub game_bot: String,
    /// Unix seconds.
    pub game_started_at: i64,
    /// Everyone seen in the game, one name per line.
    pub game_players: String,
    pub reason: String,
    pub comment: String,
    pub created_at: i64,
}
