use markhor_contract::pull_request_team::PrReviewTeam;
use serde::Deserialize;

use crate::pull_request::text::clean;

const TEAM_CAP: usize = 100;
const TEAMS_KEPT: usize = 50;

/* a team has a slug, not a login */
#[derive(Deserialize)]
pub struct Requested {
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

pub fn reviewer_logins(requests: &[Requested]) -> Vec<String> {
    requests
        .iter()
        .filter_map(|request| request.login.clone())
        .collect()
}

/* org is the repo owner */
pub fn requested_teams(requests: &[Requested], repo: &str) -> Vec<PrReviewTeam> {
    let org = repo.split('/').next().unwrap_or_default();

    requests
        .iter()
        .filter(|request| request.login.is_none())
        .filter_map(|request| {
            let slug = clean(request.slug.as_deref()?, TEAM_CAP).0;
            let name = request.name.as_deref().unwrap_or(&slug);

            Some(PrReviewTeam {
                name: clean(name, TEAM_CAP).0,
                slug: match slug.contains('/') {
                    true => slug,
                    false => format!("{org}/{slug}"),
                },
            })
        })
        .take(TEAMS_KEPT)
        .collect()
}
