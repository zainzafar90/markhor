use std::fmt::Display;
use std::time::Duration;

use markhor_contract::block::ConversationList;
use markhor_contract::reply::EnvironmentInfo;
use reqwest::{Client, StatusCode, header};
use serde::de::DeserializeOwned;
use tokio::time::{Instant, timeout_at};

use crate::tracker::counts::counts;
use crate::tracker::run::{Publish, TrackerUpdate};
use crate::tracker::sse::{Signal, SseLines, signal};
use crate::tracker::update::poll_updates;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/* server heartbeat is 15 s */
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(45);
const REFRESH_DELAY: Duration = Duration::from_millis(200);

/* Before: never streamed; After: a stream ran */
pub enum Lost {
    Unauthorized,
    Before,
    After,
}

async fn get_json<T: DeserializeOwned>(
    client: &Client,
    url: String,
    token: &str,
) -> Result<T, Lost> {
    let response = client
        .get(&url)
        .bearer_auth(token)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|_| Lost::Before)?;

    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(Lost::Unauthorized);
    }

    if !response.status().is_success() {
        return Err(Lost::Before);
    }

    response.json().await.map_err(|error| {
        log::warn!("{url}: {error}");
        Lost::Before
    })
}

async fn refresh(
    client: &Client,
    origin: &str,
    token: &str,
    publish: &Publish,
) -> Result<(), Lost> {
    let list: ConversationList =
        get_json(client, format!("{origin}/v1/conversations"), token).await?;

    publish(TrackerUpdate::Live(counts(&list)));
    Ok(())
}

/* refresh counts only when status may change */
pub async fn follow(client: &Client, origin: &str, token: &str, publish: &Publish) -> Lost {
    let environment: EnvironmentInfo =
        match get_json(client, format!("{origin}/v1/environment"), token).await {
            Ok(environment) => environment,
            Err(lost) => return lost,
        };
    let (seq, generation) = (environment.seq, environment.journal_generation);

    if let Err(lost) = refresh(client, origin, token, publish).await {
        return lost;
    }

    tokio::select! {
        lost = stream(client, origin, token, publish, seq, generation) => lost,
        () = poll_updates(client, origin, token, publish) => Lost::After,
    }
}

async fn stream(
    client: &Client,
    origin: &str,
    token: &str,
    publish: &Publish,
    seq: impl Display,
    generation: impl Display,
) -> Lost {
    let response = client
        .get(format!(
            "{origin}/v1/events?after={seq}&generation={generation}"
        ))
        .bearer_auth(token)
        .header(header::ACCEPT, "text/event-stream")
        .send()
        .await;
    let mut response = match response {
        Ok(response) if response.status() == StatusCode::UNAUTHORIZED => return Lost::Unauthorized,
        Ok(response) if response.status().is_success() => response,
        _ => return Lost::Before,
    };
    let mut lines = SseLines::default();
    let mut refresh_at: Option<Instant> = None;

    loop {
        let deadline = refresh_at.unwrap_or_else(|| Instant::now() + HEARTBEAT_TIMEOUT);
        let chunk = match timeout_at(deadline, response.chunk()).await {
            Err(_) if refresh_at.is_some() => {
                refresh_at = None;

                match refresh(client, origin, token, publish).await {
                    Ok(()) => continue,
                    Err(lost) => return lost,
                }
            }
            Err(_) | Ok(Err(_)) | Ok(Ok(None)) => return Lost::After,
            Ok(Ok(Some(chunk))) => chunk,
        };

        for record in lines.feed(&chunk) {
            match signal(&record) {
                Signal::Ignore => {}
                Signal::Refresh => {
                    refresh_at.get_or_insert_with(|| Instant::now() + REFRESH_DELAY);
                }
                Signal::Resync => return Lost::After,
            }
        }
    }
}
