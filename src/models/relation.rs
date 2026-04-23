#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerTeamContract {
    pub id: i64,
    pub player_id: i64,
    pub team_id: i64,
    pub shirt_number: Option<u16>,
    pub from_date: Option<String>,
    pub until_date: Option<String>,
    pub is_active: bool,
}