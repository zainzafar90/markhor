use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* an org team a pull request can ask */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrTeam {
    pub slug: String,
    pub name: String,
}

/* empty: user owner or refused */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrTeamList {
    pub environment_id: EnvironmentId,
    pub org: String,
    pub teams: Vec<PrTeam>,
}

/* a team already asked; slug is org/slug */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrReviewTeam {
    pub slug: String,
    pub name: String,
}
