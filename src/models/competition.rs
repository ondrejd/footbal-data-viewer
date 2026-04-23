#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionKind {
    Cup,
    League,
    Playoff,
    Playout,
}

impl CompetitionKind {
    pub const fn as_db_str(&self) -> &'static str {
        match self {
            Self::Cup => "cup",
            Self::League => "league",
            Self::Playoff => "playoff",
            Self::Playout => "playout",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Competition {
    pub id: i64,
    pub country_id: i64,
    pub name: String,
    pub kind: Option<CompetitionKind>,
    pub current_season: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonPart {
    pub id: i64,
    pub season_id: i64,
    pub previous_season_part_id: Option<i64>,
    pub competition_kind: Option<CompetitionKind>,
    pub name: String,
    pub is_current: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Season {
    pub id: i64,
    pub competition_id: i64,
    pub previous_season_id: Option<i64>,
    pub name: String,
    pub is_current: Option<bool>,
}
