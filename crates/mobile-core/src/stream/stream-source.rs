use std::future::Future;

use markhor_contract::background_task::BackgroundTasksUpdate;
use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::event::EventEnvelope;

use crate::ffi::ffi_records::ConnectionState;

pub trait ChunkBody: Send {
    fn next_chunk(&mut self) -> impl Future<Output = Result<Option<Vec<u8>>, String>> + Send;
}

pub enum Opened<B> {
    Unauthorized,
    Refused(u16),
    Body(B),
}

pub trait StreamSource: Send {
    type Body: ChunkBody;

    fn open(
        &mut self,
        after: &str,
        last_event_id: Option<&str>,
    ) -> impl Future<Output = Result<Opened<Self::Body>, String>> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resync {
    ServerAsked,
    JournalChanged,
    BrokenEvent,
}

pub trait StreamEvents: Send + Sync {
    fn on_connection(&self, state: ConnectionState);
    fn on_event(&self, envelope: EventEnvelope);
    fn on_clone_progress(&self, progress: CloneProgress);
    fn on_background_tasks(&self, update: BackgroundTasksUpdate);
    fn on_unknown_event(&self);
    fn on_resync(&self, why: Resync);
    fn on_unauthorized(&self);
}
