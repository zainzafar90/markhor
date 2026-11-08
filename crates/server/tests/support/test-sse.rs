use std::time::Duration;

use markhor_contract::event::EventEnvelope;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::support::client::Client;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseFrame {
    pub id: Option<String>,
    pub event: Option<String>,
    pub data: String,
}

pub struct SseStream {
    pub status: u16,
    reader: BufReader<TcpStream>,
    text: String,
    retry_ms: Option<u64>,
}

impl SseStream {
    pub async fn open(client: &Client, path: &str, last_event_id: Option<&str>) -> Self {
        let headers: Vec<(&str, &str)> = last_event_id
            .map(|id| vec![("Last-Event-ID", id)])
            .unwrap_or_default();

        Self::open_headers(client, path, &headers).await
    }

    pub async fn open_headers(client: &Client, path: &str, headers: &[(&str, &str)]) -> Self {
        let mut stream = TcpStream::connect(client.addr).await.expect("connect");
        let raw = client.raw_request("GET", path, headers, None);

        stream.write_all(raw.as_bytes()).await.expect("write");

        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();

        reader.read_line(&mut status_line).await.expect("status");

        let status = status_line
            .split(' ')
            .nth(1)
            .and_then(|code| code.parse().ok())
            .expect("status code");

        loop {
            let mut line = String::new();

            reader.read_line(&mut line).await.expect("header");

            if line == "\r\n" {
                break;
            }
        }

        Self {
            status,
            reader,
            text: String::new(),
            retry_ms: None,
        }
    }

    pub async fn next(&mut self, wait: Duration) -> Option<SseFrame> {
        tokio::time::timeout(wait, self.next_frame())
            .await
            .ok()
            .flatten()
    }

    /* the server's advised reconnect delay, once sent */
    pub fn retry_ms(&self) -> Option<u64> {
        self.retry_ms
    }

    pub async fn events_until(&mut self, seq: u64, wait: Duration) -> Vec<EventEnvelope> {
        let mut events = Vec::new();

        while events
            .last()
            .is_none_or(|event: &EventEnvelope| event.seq < seq)
        {
            let frame = self.next(wait).await.expect("event before timeout");
            let event: EventEnvelope = serde_json::from_str(&frame.data).expect("event parses");

            assert_eq!(frame.id, Some(event.seq.to_string()), "sse id is the seq");
            events.push(event);
        }

        events
    }

    async fn next_frame(&mut self) -> Option<SseFrame> {
        loop {
            while let Some(end) = self.text.find("\n\n") {
                let raw: String = self.text.drain(..end + 2).collect();

                self.retry_ms = retry_of(&raw).or(self.retry_ms);

                if let Some(frame) = parse_frame(&raw) {
                    return Some(frame);
                }
            }

            self.read_chunk().await?;
        }
    }

    async fn read_chunk(&mut self) -> Option<()> {
        let mut size_line = String::new();

        if self.reader.read_line(&mut size_line).await.ok()? == 0 {
            return None;
        }

        let size = usize::from_str_radix(size_line.trim(), 16).ok()?;

        if size == 0 {
            return None;
        }

        let mut chunk = vec![0; size + 2];

        self.reader.read_exact(&mut chunk).await.ok()?;
        self.text.push_str(&String::from_utf8_lossy(&chunk[..size]));

        Some(())
    }
}

fn retry_of(raw: &str) -> Option<u64> {
    raw.lines()
        .find_map(|line| line.strip_prefix("retry:"))
        .and_then(|ms| ms.trim().parse().ok())
}

fn parse_frame(raw: &str) -> Option<SseFrame> {
    let mut frame = SseFrame {
        id: None,
        event: None,
        data: String::new(),
    };
    let mut has_data = false;

    for line in raw.lines() {
        if let Some(id) = line.strip_prefix("id:") {
            frame.id = Some(id.trim().to_owned());
        } else if let Some(event) = line.strip_prefix("event:") {
            frame.event = Some(event.trim().to_owned());
        } else if let Some(data) = line.strip_prefix("data:") {
            frame.data.push_str(data.strip_prefix(' ').unwrap_or(data));
            has_data = true;
        }
    }

    has_data.then_some(frame)
}
