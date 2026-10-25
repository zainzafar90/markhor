use std::time::Duration;

use reqwest::{Client, StatusCode, header};
use serde_json::Value;
use tokio::time::{Instant, timeout_at};

use crate::tracker::counts::counts;
use crate::tracker::run::{Publish, TrackerUpdate};
use crate::tracker::sse::{Signal, SseLines, signal};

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

async fn get_json(client: &Client, url: String, token: &str) -> Result<Value, Lost> {
    let response = client
        .get(url)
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

    response.json().await.map_err(|_| Lost::Before)
}

async fn refresh(
    client: &Client,
    origin: &str,
    token: &str,
    publish: &Publish,
) -> Result<(), Lost> {
    let list = get_json(client, format!("{origin}/v1/conversations"), token).await?;
    let counts = counts(&list).map_err(|error| {
        log::warn!("{origin}: {error}");
        Lost::Before
    })?;

    publish(TrackerUpdate::Live(counts));
    Ok(())
}

/* refresh counts only when status may change */
pub async fn follow(client: &Client, origin: &str, token: &str, publish: &Publish) -> Lost {
    let environment = match get_json(client, format!("{origin}/v1/environment"), token).await {
        Ok(environment) => environment,
        Err(lost) => return lost,
    };
    let head = |key: &str| environment.get(key).and_then(Value::as_u64);
    let (Some(seq), Some(generation)) = (head("seq"), head("journal_generation")) else {
        log::warn!("{origin}: environment has no seq or journal_generation");
        return Lost::Before;
    };

    if let Err(lost) = refresh(client, origin, token, publish).await {
        return lost;
    }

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
