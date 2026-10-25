use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use zenro_contract::wire_repair::parse_lenient;

use crate::http::{Endpoint, HttpError};
use crate::reply::{Dechunker, Framing, parse_head};

pub const EVENT_PATH: &str = "/api/event";

const MAX_HEAD: usize = 64 * 1024;
const MAX_FRAME: usize = 16 * 1024 * 1024;

pub struct EventStream {
    stream: TcpStream,
    chunks: Option<Dechunker>,
    text: Vec<u8>,
}

impl EventStream {
    /* subscribed once the 200 head arrives */
    pub async fn open(endpoint: &Endpoint, limit: Duration) -> Result<Self, HttpError> {
        let mut raw = endpoint.request_head("GET", EVENT_PATH, None);

        raw.push_str("Accept: text/event-stream\r\n\r\n");

        let mut stream = match timeout(limit, TcpStream::connect(endpoint.addr)).await {
            Ok(Ok(stream)) => stream,
            Ok(Err(error)) => return Err(HttpError::Unreachable(format!("event stream: {error}"))),
            Err(_) => {
                return Err(HttpError::Unreachable(
                    "event stream: connect timed out".into(),
                ));
            }
        };

        let opened = timeout(limit, read_head(&mut stream, raw.as_bytes())).await;

        let (framing, rest) = match opened {
            Ok(Ok(head)) => head,
            Ok(Err(reason)) => {
                return Err(HttpError::Unanswered(format!("event stream: {reason}")));
            }
            Err(_) => return Err(HttpError::Unanswered("event stream: no head".into())),
        };

        let mut events = Self {
            stream,
            chunks: (framing == Framing::Chunked).then(Dechunker::default),
            text: Vec::new(),
        };

        events.feed(&rest)?;

        Ok(events)
    }

    /* Ok(None) means the server closed it */
    pub async fn next(&mut self) -> Result<Option<Value>, String> {
        let mut buffer = [0u8; 16 * 1024];

        loop {
            while let Some(frame) = take_frame(&mut self.text) {
                if let Some(event) = frame_event(&frame) {
                    return Ok(Some(event));
                }
            }

            if self.chunks.as_ref().is_some_and(|chunks| chunks.done) {
                return Ok(None);
            }

            let read = self
                .stream
                .read(&mut buffer)
                .await
                .map_err(|error| error.to_string())?;

            if read == 0 {
                return Ok(None);
            }

            self.feed(&buffer[..read])
                .map_err(|error| error.to_string())?;
        }
    }

    fn feed(&mut self, bytes: &[u8]) -> Result<(), HttpError> {
        let decoded = match &mut self.chunks {
            Some(chunks) => chunks.push(bytes).map_err(HttpError::Unanswered)?,
            None => bytes.to_vec(),
        };

        self.text
            .extend(decoded.into_iter().filter(|byte| *byte != b'\r'));

        if self.text.len() > MAX_FRAME {
            return Err(HttpError::Unanswered(format!(
                "event frame exceeds {MAX_FRAME} bytes"
            )));
        }

        Ok(())
    }
}

async fn read_head(stream: &mut TcpStream, raw: &[u8]) -> Result<(Framing, Vec<u8>), String> {
    stream
        .write_all(raw)
        .await
        .map_err(|error| error.to_string())?;

    let mut bytes = Vec::new();
    let mut buffer = [0u8; 4096];

    loop {
        let read = stream
            .read(&mut buffer)
            .await
            .map_err(|error| error.to_string())?;

        if read == 0 {
            return Err("closed before the head".to_owned());
        }

        bytes.extend_from_slice(&buffer[..read]);

        if let Some(head) = parse_head(&bytes)? {
            if head.status != 200 {
                return Err(format!("HTTP {}", head.status));
            }

            return Ok((head.framing, bytes.split_off(head.body_start)));
        }

        if bytes.len() > MAX_HEAD {
            return Err("head too large".to_owned());
        }
    }
}

fn take_frame(text: &mut Vec<u8>) -> Option<Vec<u8>> {
    let end = text.windows(2).position(|window| window == b"\n\n")?;
    let frame = text.drain(..end + 2).collect();

    Some(frame)
}

fn frame_event(frame: &[u8]) -> Option<Value> {
    let text = String::from_utf8_lossy(frame);

    let data: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|data| data.strip_prefix(' ').unwrap_or(data))
        .collect();

    if data.is_empty() {
        return None;
    }

    match parse_lenient(&data.join("\n")) {
        Ok(event) => Some(event),
        Err(error) => {
            tracing::debug!(%error, "ignored non-JSON opencode event");

            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_split_on_blank_lines_and_keep_only_json_data() {
        let mut text =
            b"id: 1\ndata: {\"type\":\"a\"}\n\n: ping\n\ndata: nope\n\ndata: {\"ty".to_vec();

        let first = take_frame(&mut text).unwrap();
        let comment = take_frame(&mut text).unwrap();
        let junk = take_frame(&mut text).unwrap();

        assert_eq!(frame_event(&first).unwrap()["type"], "a");
        assert_eq!(frame_event(&comment), None);
        assert_eq!(frame_event(&junk), None);
        assert_eq!(take_frame(&mut text), None);
        assert_eq!(text, b"data: {\"ty");
    }
}
