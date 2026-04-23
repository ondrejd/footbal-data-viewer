#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchStatus {
    Scheduled,
    Live,
    Finished,
    Postponed,
    Cancelled,
    Awarded,
    Unknown(String),
}

impl MatchStatus {
    pub fn as_db_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Live => "live",
            Self::Finished => "finished",
            Self::Postponed => "postponed",
            Self::Cancelled => "cancelled",
            Self::Awarded => "awarded",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub id: i64,
    pub season_part_id: i64,
    pub home_team_id: i64,
    pub away_team_id: i64,
    pub round: Option<i16>,
    pub played_at: Option<String>,
    pub result: Option<String>,
    pub status: MatchStatus,
    pub review_url: Option<String>,
    pub is_rewiew_parsed: bool,
    pub review_parsed_at: Option<i64>,
}
