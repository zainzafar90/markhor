use markhor_contract::pull_request_write::PrWrite;

use crate::op_error::OpError;
use crate::pull_request::read::Reader;
use crate::pull_request::write_stop::WriteStop;

fn thread_of(write: &PrWrite) -> Option<&str> {
    match write {
        PrWrite::Reply { thread_id, .. } | PrWrite::Resolve { thread_id, .. } => Some(thread_id),
        _ => None,
    }
}

/* a thread id is global; only this pull request's own threads pass */
pub async fn require_own_thread(
    reader: &Reader<'_>,
    number: u64,
    write: &PrWrite,
) -> Result<(), WriteStop> {
    let Some(thread_id) = thread_of(write) else {
        return Ok(());
    };
    let conversation = reader.conversation(number, true).await?;

    if conversation
        .threads
        .iter()
        .any(|thread| thread.id == thread_id)
    {
        return Ok(());
    }

    Err(OpError::not_found("that thread is not on this pull request").into())
}
