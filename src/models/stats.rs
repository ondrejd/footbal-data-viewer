#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamStatKind {
    Possession,
    Shots,
    ShotsOnTarget,
    ShotsBlocked,
    Corners,
    Fouls,
    YellowCards,
    RedCards,
    Offsides,
    Passes,
    PassesAccuracy,
    DuelsWon,
    ExpectedGoals,
    Unknown(String),
}

impl TeamStatKind {
    pub fn as_db_str(&self) -> &str {
        match self {
            Self::Possession => "possession",
            Self::Shots => "shots",
            Self::ShotsOnTarget => "shots_on_target",
            Self::ShotsBlocked => "shots_blocked",
            Self::Corners => "corners",
            Self::Fouls => "fouls",
            Self::YellowCards => "yellow_cards",
            Self::RedCards => "red_cards",
            Self::Offsides => "offsides",
            Self::Passes => "passes",
            Self::PassesAccuracy => "passes_accuracy",
            Self::DuelsWon => "duels_won",
            Self::ExpectedGoals => "expected_goals",
            Self::Unknown(raw) => raw.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamMatchStat {
    pub id: i64,
    pub match_id: i64,
    pub team_id: i64,
    pub kind: TeamStatKind,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerStatKind {
    Minutes,
    Goals,
    Assists,
    Shots,
    ShotsOnTarget,
    ShotsBlocked,
    Passes,
    KeyPasses,
    Tackles,
    Saves,
    YellowCards,
    RedCards,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerMatchStat {
    pub id: i64,
    pub match_id: i64,
    pub player_id: i64,
    pub team_id: Option<i64>,
    pub kind: PlayerStatKind,
    pub value: String,
}
