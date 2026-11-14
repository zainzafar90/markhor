use std::collections::VecDeque;
use std::sync::Mutex;

use markhor_contract::background_task::BackgroundTasksUpdate;
use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::EnvironmentId;

use super::stream_loop::{StreamEnd, run_stream};
use super::stream_record::Journal;
use super::stream_source::{ChunkBody, Opened, Resync, StreamEvents, StreamSource};
use crate::ffi::ffi_records::ConnectionState;

pub const TEXT: &str = include_str!("../../../contract/fixtures/event-run-text.json");
pub const REASONING: &str = include_str!("../../../contract/fixtures/event-run-reasoning.json");
pub const RESYNC: &str = include_str!("../../../contract/fixtures/stream-resync-required.json");
pub const TODOS: &str = include_str!("../../../contract/fixtures/event-run-todos.json");

pub enum Script {
    Body(Vec<String>, bool),
    Unauthorized,
    Down,
    Stall,
}

pub struct Chunks {
    chunks: VecDeque<String>,
    hang: bool,
}

impl ChunkBody for Chunks {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, String> {
        if let Some(chunk) = self.chunks.pop_front() {
            return Ok(Some(chunk.into_bytes()));
        }

        if self.hang {
            std::future::pending::<()>().await;
        }

        Ok(None)
    }
}

#[derive(Default)]
pub struct Rig {
    pub scripts: VecDeque<Script>,
    pub requests: Vec<(String, Option<String>)>,
}

impl StreamSource for Rig {
    type Body = Chunks;

    async fn open(&mut self, after: &str, last: Option<&str>) -> Result<Opened<Chunks>, String> {
        self.requests
            .push((after.to_owned(), last.map(str::to_owned)));

        match self.scripts.pop_front() {
            Some(Script::Body(chunks, hang)) => Ok(Opened::Body(Chunks {
                chunks: chunks.into(),
                hang,
            })),
            Some(Script::Unauthorized) => Ok(Opened::Unauthorized),
            Some(Script::Down) => Err("down".into()),
            Some(Script::Stall) => std::future::pending().await,
            None => std::future::pending().await,
        }
    }
}

#[derive(Default)]
pub struct Seen {
    pub seqs: Mutex<Vec<u64>>,
    pub states: Mutex<Vec<ConnectionState>>,
    pub resyncs: Mutex<Vec<Resync>>,
    pub clones: Mutex<Vec<CloneProgress>>,
    pub tasks: Mutex<Vec<BackgroundTasksUpdate>>,
    pub unknown: Mutex<u32>,
    pub unauthorized: Mutex<u32>,
}

impl StreamEvents for Seen {
    fn on_connection(&self, state: ConnectionState) {
        self.states.lock().unwrap().push(state);
    }

    fn on_event(&self, envelope: EventEnvelope) {
        self.seqs.lock().unwrap().push(envelope.seq);
    }

    fn on_clone_progress(&self, progress: CloneProgress) {
        self.clones.lock().unwrap().push(progress);
    }

    fn on_background_tasks(&self, update: BackgroundTasksUpdate) {
        self.tasks.lock().unwrap().push(update);
    }

    fn on_unknown_event(&self) {
        *self.unknown.lock().unwrap() += 1;
    }

    fn on_resync(&self, why: Resync) {
        self.resyncs.lock().unwrap().push(why);
    }

    fn on_unauthorized(&self) {
        *self.unauthorized.lock().unwrap() += 1;
    }
}

pub fn journal() -> Journal {
    let id = "01920000-0000-7000-8000-00000000e001".parse().unwrap();

    Journal {
        environment_id: EnvironmentId(id),
        generation: 1,
    }
}

pub fn event(template: &str, seq: u64) -> String {
    let mut value: serde_json::Value = serde_json::from_str(template).unwrap();

    value["seq"] = seq.into();
    value.to_string()
}

pub fn record(id: u64, template: &str) -> String {
    format!("id: {id}\ndata: {}\n\n", event(template, id))
}

pub async fn drive(scripts: Vec<Script>, after: u64) -> (StreamEnd, Rig, Seen) {
    let mut rig = Rig {
        scripts: scripts.into(),
        requests: Vec::new(),
    };
    let seen = Seen::default();
    let end = run_stream(&mut rig, &seen, journal(), after).await;

    (end, rig, seen)
}
