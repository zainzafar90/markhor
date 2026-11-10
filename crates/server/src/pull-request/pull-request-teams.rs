use markhor_contract::pull_request_facts::PrFailure;
use markhor_contract::pull_request_team::PrTeam;
use serde::Deserialize;

use crate::git::capped::Flow;
use crate::pull_request::failure::classify;
use crate::pull_request::gh::{JSON_CAP, limits, refused, stream_refusal};
use crate::pull_request::json::unreadable;
use crate::pull_request::repo::Scope;
use crate::pull_request::text::clean;
use crate::pull_request::write_people::team_slug_ok;

pub const TEAMS_CAP: usize = 100;
const NAME_CAP: usize = 255;

#[derive(Deserialize)]
struct Raw {
    slug: String,
    #[serde(default)]
    name: Option<String>,
}

pub fn org_of(repo: &str) -> &str {
    repo.split('/').next().unwrap_or_default()
}

pub fn parse_teams(text: &str) -> Result<Vec<PrTeam>, PrFailure> {
    let raw: Vec<Raw> = serde_json::from_str(text).map_err(|error| unreadable("teams", error))?;

    Ok(raw
        .into_iter()
        .filter(|team| team_slug_ok(&team.slug))
        .take(TEAMS_CAP)
        .map(|team| PrTeam {
            name: clean(team.name.as_deref().unwrap_or(&team.slug), NAME_CAP).0,
            slug: team.slug,
        })
        .collect())
}

/* 404 and 403 mean no teams */
pub fn no_teams(stderr: &str) -> bool {
    let text = stderr.to_lowercase();

    (text.contains("http 404") || text.contains("http 403"))
        && classify(stderr) != markhor_contract::pull_request_facts::PrFailureClass::GhRateLimited
}

pub async fn read_teams(scope: Scope<'_>) -> Result<Vec<PrTeam>, PrFailure> {
    let path = format!("orgs/{}/teams?per_page={TEAMS_CAP}", org_of(scope.repo));
    let args = ["api", path.as_str()];
    let mut out = Vec::new();
    let mut sink = |line: &[u8]| {
        out.extend_from_slice(line);

        Flow::Continue
    };

    match stream_refusal(scope.dir, &args, limits(JSON_CAP), &mut sink).await? {
        Ok(true) => Err(unreadable("gh", "output is over the size cap")),
        Ok(false) => parse_teams(&String::from_utf8_lossy(&out)),
        Err(stderr) if no_teams(&stderr) => Ok(Vec::new()),
        Err(stderr) => Err(refused(scope.dir, &stderr).await),
    }
}

#[cfg(test)]
#[path = "pull-request-teams-tests.rs"]
mod tests;
