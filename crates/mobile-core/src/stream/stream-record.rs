use markhor_contract::background_task::{BACKGROUND_TASKS_EVENT, BackgroundTasksUpdate};
use markhor_contract::clone_progress::{CLONE_PROGRESS_EVENT, CloneProgress};
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::EnvironmentId;

use crate::stream::stream_source::{Resync, StreamEvents};
use crate::stream::stream_sse_parser::SseRecord;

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

/* unknown-type test relies on serde wording */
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
        events.on_resync(Resync::ServerAsked);

        return Step::Stop;
    }

    if event == CLONE_PROGRESS_EVENT {
        if let Ok(progress) = serde_json::from_str::<CloneProgress>(&data) {
            events.on_clone_progress(progress);
        }

        return Step::Continue;
    }

    if event == BACKGROUND_TASKS_EVENT {
        if let Ok(update) = serde_json::from_str::<BackgroundTasksUpdate>(&data) {
            events.on_background_tasks(update);
        }

        return Step::Continue;
    }

    match serde_json::from_str::<EventEnvelope>(&data) {
        Ok(envelope) => {
            if envelope.environment_id != journal.environment_id
                || envelope.journal_generation != journal.generation
            {
                events.on_resync(Resync::JournalChanged);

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
            events.on_resync(Resync::BrokenEvent);

            Step::Stop
        }
    }
}
