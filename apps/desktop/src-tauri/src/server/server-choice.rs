use reqwest::Client;
use serde::Serialize;

use crate::server::origin::{has_pair_token, origin_of};
use crate::server::probe::{Probe, probe};
use crate::shell::settings::SavedServer;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub name: String,
    pub origin: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Tried {
    pub name: String,
    pub origin: String,
    pub probe: Probe,
}

/* last used first, then launchd, then saved */
pub fn candidates(
    last: Option<&str>,
    launchd: Option<String>,
    saved: &[SavedServer],
) -> Vec<Candidate> {
    let mut list: Vec<Candidate> = Vec::new();
    let launchd = launchd.map(|origin| Candidate {
        name: "This Mac (launchd)".to_owned(),
        origin,
    });
    let saved = saved.iter().filter_map(|server| {
        origin_of(&server.url).ok().map(|origin| Candidate {
            name: server.name.clone(),
            origin,
        })
    });

    for candidate in launchd.into_iter().chain(saved) {
        if !list.iter().any(|known| known.origin == candidate.origin) {
            list.push(candidate);
        }
    }

    if let Some(last) = last.and_then(|text| origin_of(text).ok()) {
        let position = list.iter().position(|known| known.origin == last);
        let candidate = match position {
            Some(index) => list.remove(index),
            None => Candidate {
                name: "Last used".to_owned(),
                origin: last,
            },
        };

        list.insert(0, candidate);
    }

    list
}

/* probes run together; first Markhor in list order wins */
pub async fn choose(client: &Client, list: Vec<Candidate>) -> Result<Candidate, Vec<Tried>> {
    let probes: Vec<_> = list
        .iter()
        .map(|candidate| {
            let client = client.clone();
            let origin = candidate.origin.clone();

            tauri::async_runtime::spawn(async move { probe(&client, &origin).await })
        })
        .collect();
    let mut tried = Vec::new();

    for (candidate, handle) in list.into_iter().zip(probes) {
        let result = handle.await.unwrap_or_else(|error| {
            log::error!("probe of {} failed: {error}", candidate.origin);
            Probe::Unreachable
        });

        if result == Probe::Markhor {
            return Ok(candidate);
        }

        tried.push(Tried {
            name: candidate.name,
            origin: candidate.origin,
            probe: result,
        });
    }

    Err(tried)
}

/* a pasted address or pair link, checked live */
pub async fn pair_candidate(
    client: &Client,
    address: &str,
) -> Result<(Candidate, Option<String>), String> {
    let origin = origin_of(address)?;

    match probe(client, &origin).await {
        Probe::Markhor => {}
        Probe::OtherService => return Err(format!("{origin} answers, but it is not Markhor")),
        Probe::Unreachable => return Err(format!("{origin} does not answer")),
    }

    let pair_url = has_pair_token(address).then(|| address.trim().to_owned());
    let candidate = Candidate {
        name: origin.clone(),
        origin,
    };

    Ok((candidate, pair_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(url: &str) -> SavedServer {
        SavedServer {
            name: "Saved".to_owned(),
            url: url.to_owned(),
        }
    }

    #[test]
    fn last_used_leads_and_duplicates_drop() {
        let list = candidates(
            Some("https://vps.ts.net/"),
            Some("http://100.1.1.1:7420".to_owned()),
            &[saved("http://100.1.1.1:7420/"), saved("https://vps.ts.net")],
        );
        let origins: Vec<_> = list.iter().map(|item| item.origin.as_str()).collect();

        assert_eq!(origins, ["https://vps.ts.net", "http://100.1.1.1:7420"]);
        assert_eq!(list[1].name, "This Mac (launchd)");
    }

    #[test]
    fn unknown_last_used_is_still_tried_first() {
        let list = candidates(
            Some("http://127.0.0.1:7499"),
            None,
            &[saved("http://127.0.0.1:7420")],
        );

        assert_eq!(list[0].name, "Last used");
        assert_eq!(list.len(), 2);
    }
}
