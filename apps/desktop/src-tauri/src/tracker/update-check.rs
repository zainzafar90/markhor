use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::Deserialize;
use tokio::time::sleep;

use crate::tracker::run::{Publish, TrackerUpdate};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(3600);

#[derive(Deserialize)]
struct UpdateReply {
    release: Release,
}

#[derive(Deserialize)]
struct Release {
    kind: String,
    latest: Option<String>,
}

/* only an available release with a tag counts */
fn available(body: &str) -> Option<String> {
    let reply: UpdateReply = serde_json::from_str(body)
        .inspect_err(|error| log::warn!("unexpected update reply: {error}"))
        .ok()?;

    match reply.release {
        Release {
            kind,
            latest: Some(latest),
        } if kind == "available" && !latest.is_empty() => Some(latest),
        _ => None,
    }
}

async fn fetch(client: &Client, origin: &str, token: &str) -> Result<String, String> {
    let response = client
        .get(format!("{origin}/v1/update"))
        .bearer_auth(token)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?;

    if response.status() != StatusCode::OK {
        return Err(format!("status {}", response.status()));
    }

    response
        .text()
        .await
        .map_err(|error| error.without_url().to_string())
}

/* never ends; dropped when the link drops */
pub async fn poll_updates(client: &Client, origin: &str, token: &str, publish: &Publish) {
    loop {
        /* a failed poll keeps what the tray shows */
        match fetch(client, origin, token).await {
            Ok(body) => publish(TrackerUpdate::Update(available(&body))),
            Err(why) => log::warn!("{origin}/v1/update: {why}"),
        }

        sleep(CHECK_EVERY).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_release_yields_its_tag() {
        let body = r#"{"current":null,"release":{"kind":"available","latest":"v0.1.0-742-g9c1d2e3f","notes_url":"x","checked_at_unix":1},"install":{"kind":"idle"},"can_install":true}"#;

        assert_eq!(available(body).as_deref(), Some("v0.1.0-742-g9c1d2e3f"));
    }

    #[test]
    fn other_kinds_and_junk_mean_no_update() {
        assert_eq!(
            available(r#"{"release":{"kind":"up_to_date","latest":"v1"}}"#),
            None
        );
        assert_eq!(available(r#"{"release":{"kind":"available"}}"#), None);
        assert_eq!(available("<html>Not Found</html>"), None);
        assert_eq!(available(r#"{"release":null}"#), None);
    }
}
