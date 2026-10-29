use zenro_contract::event::{EventEnvelope, ResyncRequired};
use zenro_contract::ids::EnvironmentId;

use crate::stream::stream_source::StreamEvents;
use crate::stream::stream_sse_parser::SseRecord;

/* the journal the list was read from */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Journal {
    pub environment_id: EnvironmentId,
    pub generation: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Continue,
    Stop,
}

/* serde names an unrecognised tag this way; a known tag with bad data differs */
fn is_unknown_type(error: &serde_json::Error) -> bool {
    error.to_string().starts_with("unknown variant")
}

fn seq_of(data: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(data).ok()?;

    value.get("seq")?.as_u64().map(|seq| seq.to_string())
}

pub fn handle_record(
    record: SseRecord,
    journal: Journal,
    events: &impl StreamEvents,
    cursor: &mut Option<String>,
) -> Step {
    let SseRecord::Message { id, event, data } = record else {
        return Step::Continue;
    };

    if event == "heartbeat" {
        return Step::Continue;
    }

    if event == "resync_required" {
        let reason = serde_json::from_str::<ResyncRequired>(&data)
            .map_or_else(|_| "invalid resync body".to_owned(), |resync| resync.reason);

        events.on_resync(&reason);

        return Step::Stop;
    }

    match serde_json::from_str::<EventEnvelope>(&data) {
        Ok(envelope) => {
            if envelope.environment_id != journal.environment_id
                || envelope.journal_generation != journal.generation
            {
                events.on_resync("journal generation changed");

                return Step::Stop;
            }

            *cursor = Some(id.unwrap_or_else(|| envelope.seq.to_string()));
            events.on_event(envelope);

            Step::Continue
        }
        Err(error) if is_unknown_type(&error) => {
            *cursor = id.or_else(|| seq_of(&data)).or_else(|| cursor.take());
            events.on_unknown_event();

            Step::Continue
        }
        Err(_) => {
            events.on_resync("an event broke the contract");

            Step::Stop
        }
    }
}
