use std::future::Future;

use zenro_contract::event::EventEnvelope;

use crate::ffi::ffi_records::ConnectionState;

/* one network read: bytes, the clean end, or a failure */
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

    /* after: the first seq to want; last_event_id wins when set */
    fn open(
        &mut self,
        after: &str,
        last_event_id: Option<&str>,
    ) -> impl Future<Output = Result<Opened<Self::Body>, String>> + Send;
}

/* what the loop reports; the session decides what each means */
pub trait StreamEvents: Send + Sync {
    fn on_connection(&self, state: ConnectionState);
    fn on_event(&self, envelope: EventEnvelope);
    /* a type this app does not know; its cursor still advances */
    fn on_unknown_event(&self);
    fn on_resync(&self, reason: &str);
    fn on_unauthorized(&self);
}
