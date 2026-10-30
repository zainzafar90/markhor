use markhor_contract::event::{Event, EventEnvelope};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SseRecord {
    pub event: Option<String>,
    pub id: Option<String>,
    pub data: String,
}

/* minimal text/event-stream framing: event, id, data */
#[derive(Default)]
pub struct SseLines {
    buffer: Vec<u8>,
    current: SseRecord,
}

impl SseLines {
    /* bytes: chunks may split UTF-8 characters */
    pub fn feed(&mut self, chunk: &[u8]) -> Vec<SseRecord> {
        self.buffer.extend_from_slice(chunk);

        let mut records = Vec::new();

        while let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') {
            let bytes: Vec<u8> = self.buffer.drain(..=end).collect();
            let text = String::from_utf8_lossy(&bytes);
            let line = text.trim_end_matches(['\n', '\r']);

            if line.is_empty() {
                let record = std::mem::take(&mut self.current);

                if record.event.is_some() || !record.data.is_empty() {
                    records.push(record);
                }

                continue;
            }

            let (field, value) = line.split_once(':').unwrap_or((line, ""));
            let value = value.strip_prefix(' ').unwrap_or(value).to_owned();

            match field {
                "event" => self.current.event = Some(value),
                "id" => self.current.id = Some(value),
                "data" if self.current.data.is_empty() => self.current.data = value,
                "data" => {
                    self.current.data.push('\n');
                    self.current.data.push_str(&value);
                }
                _ => {}
            }
        }

        records
    }
}

/* streamed text and tool output never change status */
fn quiet(event: &Event) -> bool {
    matches!(
        event,
        Event::RunText { .. }
            | Event::RunReasoning { .. }
            | Event::RunToolCall { .. }
            | Event::RunToolResult { .. }
            | Event::RunUsage(_)
            | Event::RunContext(_)
            | Event::RunCompacted(_)
            | Event::UsageLimitsObserved(_)
    )
}

pub enum Signal {
    Ignore,
    Refresh,
    Resync,
}

pub fn signal(record: &SseRecord) -> Signal {
    match record.event.as_deref() {
        Some("resync_required") => return Signal::Resync,
        Some("heartbeat") => return Signal::Ignore,
        _ => {}
    }

    match serde_json::from_str::<EventEnvelope>(&record.data) {
        Ok(envelope) if quiet(&envelope.event) => Signal::Ignore,
        _ => Signal::Refresh,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_records_across_chunks() {
        let mut lines = SseLines::default();

        assert!(lines.feed(b"id: 7\ndata: {\"type\":").is_empty());

        let records = lines.feed(b"\"run.ended\"}\n\n:keepalive\n\n");

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id.as_deref(), Some("7"));
        assert!(matches!(signal(&records[0]), Signal::Refresh));
    }

    #[test]
    fn streamed_text_and_heartbeats_are_quiet() {
        let text = SseRecord {
            data: r#"{"environment_id":"01a172d9-dc64-743a-a601-c37457ba2e8d","journal_generation":1,"seq":7,"conversation_id":null,"run_id":null,"command_id":null,"at":"2026-01-01T00:00:00Z","type":"run.text","data":{"block_id":"run:x","text":"hi"}}"#.to_owned(),
            ..SseRecord::default()
        };
        let beat = SseRecord {
            event: Some("heartbeat".to_owned()),
            ..SseRecord::default()
        };

        assert!(matches!(signal(&text), Signal::Ignore));
        assert!(matches!(signal(&beat), Signal::Ignore));
    }
}
