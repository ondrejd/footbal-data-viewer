#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerPosition {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub id: i64,
    pub current_team_id: Option<i64>,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub position: Option<PlayerPosition>,
    pub country_id: Option<i64>,
    pub birth_date: Option<String>,
    pub profile_url: Option<String>,    // URL to the player's profile page on the source website
    pub is_profile_parsed: bool,        // Indicates if the profile page has been parsed for additional details
    pub profile_parsed_at: Option<i64>, // Unix timestamp of when the profile was last parsed
    pub photo_url: Option<String>,      // URL to the player's photo
    pub photo: Option<Vec<u8>>,         // Binary photo content downloaded from photo_url
}
