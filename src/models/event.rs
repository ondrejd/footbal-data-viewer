#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchEventKind {
    Goal,
    OwnGoal,
    Penalty,
    PenaltyMissed,
    CardYellow,
    CardRed,
    Faul,
    Offside,
    ThrowIn,
    Corner,
    FreeKick,
    SubstitutionIn,
    SubstitutionOut,
    Unknown(String),
}

impl MatchEventKind {
    pub fn as_db_str(&self) -> &str {
        match self {
            Self::Goal => "goal",
            Self::OwnGoal => "own_goal",
            Self::Penalty => "penalty",
            Self::PenaltyMissed => "penalty_missed",
            Self::CardYellow => "card_yellow",
            Self::CardRed => "card_red",
            Self::Faul => "faul",
            Self::Offside => "offside",
            Self::ThrowIn => "throw_in",
            Self::Corner => "corner",
            Self::FreeKick => "free_kick",
            Self::SubstitutionIn => "substitution_in",
            Self::SubstitutionOut => "substitution_out",
            Self::Unknown(raw) => raw.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchEvent {
    pub id: i64,
    pub match_id: i64,
    pub team_id: Option<i64>,
    pub player_id: Option<i64>,
    pub related_player_id: Option<i64>,
    pub minute: Option<u16>,
    pub minute_add: Option<u16>,
    pub kind: MatchEventKind,
    pub note: Option<String>,
    pub value: Option<String>,
}
