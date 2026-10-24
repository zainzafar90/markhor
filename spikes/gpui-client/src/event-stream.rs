use std::io::{BufRead, BufReader};
use std::thread;
use std::time::{Duration, Instant};

use futures::channel::mpsc::UnboundedSender;
use serde::Deserialize;
use ureq::Agent;

use crate::spike_config::Config;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatEvent {
    Text {
        conversation_id: String,
        block_id: String,
        text: String,
    },
    Other,
}

#[derive(Debug)]
pub enum StreamItem {
    Event {
        seq: u64,
        event: ChatEvent,
        received: Instant,
    },
    Resync(String),
}

#[derive(Deserialize)]
struct Envelope {
    conversation_id: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    data: serde_json::Value,
}

pub fn parse_event(json: &str) -> Result<ChatEvent, serde_json::Error> {
    let envelope: Envelope = serde_json::from_str(json)?;

    if envelope.kind != "run.text" {
        return Ok(ChatEvent::Other);
    }

    #[derive(Deserialize)]
    struct TextData {
        block_id: String,
        text: String,
    }

    let data: TextData = serde_json::from_value(envelope.data)?;

    Ok(ChatEvent::Text {
        conversation_id: envelope.conversation_id,
        block_id: data.block_id,
        text: data.text,
    })
}

enum Ended {
    Closed,
    Resync,
    ReceiverGone,
}

fn read_stream(
    agent: &Agent,
    config: &Config,
    cursor: &mut u64,
    generation: u64,
    tx: &UnboundedSender<StreamItem>,
) -> Result<Ended, String> {
    let url = format!(
        "{}/v1/events?after={cursor}&generation={generation}",
        config.base_url
    );
    let response = agent
        .get(&url)
        .header("Authorization", &format!("Bearer {}", config.token))
        .call()
        .map_err(|error| error.to_string())?;

    if response.status().as_u16() != 200 {
        return Err(format!("events: HTTP {}", response.status()));
    }

    let reader = BufReader::new(response.into_body().into_reader());
    let mut event_name = String::new();
    let mut seq = *cursor;
    let mut data = String::new();

    for line in reader.lines() {
        let line = line.map_err(|error| error.to_string())?;

        if let Some(id) = line.strip_prefix("id:") {
            seq = id
                .trim()
                .parse()
                .map_err(|_| format!("bad event id {id:?}"))?;
        } else if let Some(name) = line.strip_prefix("event:") {
            event_name = name.trim().to_owned();
        } else if let Some(chunk) = line.strip_prefix("data:") {
            data.push_str(chunk.strip_prefix(' ').unwrap_or(chunk));
        } else if line.is_empty() && !data.is_empty() {
            let item = if event_name == "resync_required" {
                StreamItem::Resync(std::mem::take(&mut data))
            } else {
                let event = parse_event(&data).map_err(|error| error.to_string())?;

                *cursor = seq;

                StreamItem::Event {
                    seq,
                    event,
                    received: Instant::now(),
                }
            };
            let resync = matches!(item, StreamItem::Resync(_));

            data.clear();
            event_name.clear();

            if tx.unbounded_send(item).is_err() {
                return Ok(Ended::ReceiverGone);
            }

            if resync {
                return Ok(Ended::Resync);
            }
        }
    }

    Ok(Ended::Closed)
}

/* reconnects from the last seen seq */
pub fn spawn_event_stream(
    config: Config,
    after: u64,
    generation: u64,
    tx: UnboundedSender<StreamItem>,
) {
    thread::spawn(move || {
        let agent: Agent = Agent::config_builder()
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        let mut cursor = after;
        let mut backoff = Duration::from_millis(250);

        loop {
            match read_stream(&agent, &config, &mut cursor, generation, &tx) {
                Ok(Ended::Resync | Ended::ReceiverGone) => return,
                Ok(Ended::Closed) => {
                    eprintln!("events: stream closed at seq {cursor}; reconnecting")
                }
                Err(error) => eprintln!("events: {error} at seq {cursor}; retrying in {backoff:?}"),
            }

            if tx.is_closed() {
                return;
            }

            thread::sleep(backoff);
            backoff = (backoff * 2).min(MAX_BACKOFF);
        }
    });
}
