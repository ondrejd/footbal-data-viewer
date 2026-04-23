#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub id: i64,
    pub country_id: i64,
    pub name: String,
    pub name_2: Option<String>,
    pub name_3: Option<String>,
    pub logo_url: Option<String>,       // URL to the team's icon or logo
    pub logo: Option<Vec<u8>>,          // Binary logo content downloaded from logo_url
    pub profile_url: Option<String>,    // URL to the team's profile page on the source website
    pub is_profile_parsed: bool,        // Indicates if the profile page has been parsed for additional details
    pub profile_parsed_at: Option<i64>, // Unix timestamp of when the profile was last parsed
}
