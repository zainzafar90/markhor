use std::sync::Arc;

use zenro_contract::ids::EnvironmentId;
use zenro_contract::pull_request_detail::PrHeader;
use zenro_contract::pull_request_draft::PrDraftKind;
use zenro_contract::pull_request_facts::PrPart;
use zenro_contract::pull_request_write::{PrWrite, PrWriteReply, PrWriteRequest};

use crate::op_error::OpError;
use crate::pull_request::event::announce_parts;
use crate::pull_request::read::Reader;
use crate::pull_request::repo::Scope;
use crate::pull_request::state::PrCaches;
use crate::pull_request::write_check::check_write;
use crate::pull_request::write_drafts::discard_draft;
use crate::pull_request::write_rerun::{failing_runs, rerun_all};
use crate::pull_request::write_send::{Target, send};
use crate::pull_request::write_stop::{WriteStop, head_moved};
use crate::store::handle::Store;

pub struct Writer<'a> {
    pub scope: Scope<'a>,
    pub caches: &'a PrCaches,
    pub store: &'a Store,
    pub env: EnvironmentId,
}

/* the parts a device must read again */
pub fn parts_of(write: &PrWrite) -> Vec<PrPart> {
    match write {
        PrWrite::Comment { .. } | PrWrite::Reply { .. } | PrWrite::Resolve { .. } => {
            vec![PrPart::Conversation]
        }
        PrWrite::Review { .. } => vec![PrPart::Header, PrPart::Conversation],
        PrWrite::Edit { .. } | PrWrite::Ready { .. } | PrWrite::Open { .. } => {
            vec![PrPart::Header]
        }
        PrWrite::Rerun {} => vec![PrPart::Checks],
    }
}

/* the draft this text came from */
fn sent_draft(write: &PrWrite) -> Option<(PrDraftKind, Option<&str>)> {
    match write {
        PrWrite::Comment { .. } => Some((PrDraftKind::Comment, None)),
        PrWrite::Reply { thread_id, .. } => Some((PrDraftKind::Reply, Some(thread_id.as_str()))),
        PrWrite::Review { .. } => Some((PrDraftKind::Review, None)),
        _ => None,
    }
}

/* never retried: the caller decides after reading the PR */
pub async fn write_pr(
    writer: &Writer<'_>,
    request: &PrWriteRequest,
) -> Result<PrWriteReply, WriteStop> {
    check_write(&request.write)?;

    let reader = Reader {
        scope: writer.scope,
        caches: writer.caches,
        force: true,
    };
    let header = reader.header(request.number, true).await?;

    if header.head_sha != request.head {
        return Err(head_moved().into());
    }

    if matches!(request.write, PrWrite::Rerun {}) {
        return rerun(writer, &reader, &header, request).await;
    }

    let target = Target {
        scope: writer.scope,
        number: request.number,
        head: &request.head,
    };

    send(&target, &request.write).await?;

    Ok(settle(writer, &reader, &header, request).await)
}

async fn rerun(
    writer: &Writer<'_>,
    reader: &Reader<'_>,
    header: &Arc<PrHeader>,
    request: &PrWriteRequest,
) -> Result<PrWriteReply, WriteStop> {
    let checks = reader.checks(request.number, true).await?;

    if checks.checks.head_sha != request.head {
        return Err(head_moved().into());
    }

    let ids = failing_runs(&checks.checks, header)?;
    let (started, result) = rerun_all(writer.scope, &ids).await;

    if started == 0 {
        result?;

        return Err(OpError::invalid("no run was started").into());
    }

    /* runs that started are announced even if a later one failed */
    let reply = settle(writer, reader, header, request).await;

    result?;

    Ok(reply)
}

fn reply_of(writer: &Writer<'_>, request: &PrWriteRequest, head: String) -> PrWriteReply {
    PrWriteReply {
        environment_id: writer.env,
        number: request.number,
        head,
        changed: parts_of(&request.write),
    }
}

/* the write landed; nothing here may turn it into a failure */
async fn settle(
    writer: &Writer<'_>,
    reader: &Reader<'_>,
    header: &Arc<PrHeader>,
    request: &PrWriteRequest,
) -> PrWriteReply {
    writer.caches.forget_pr(writer.scope, request.number);

    if let Some((kind, thread)) = sent_draft(&request.write)
        && let Err(error) = discard_draft(
            writer.store,
            writer.scope.repo,
            request.number,
            kind,
            thread,
        )
        .await
    {
        tracing::warn!(number = request.number, %error, "could not drop a sent pr draft");
    }

    let head = head_after(reader, header, request.number).await;
    let reply = reply_of(writer, request, head);

    announce_parts(
        writer.store,
        header.repo.clone(),
        request.number,
        Some(reply.head.clone()),
        reply.changed.clone(),
    )
    .await;

    reply
}

/* a failed re-read keeps the head checked just before the write */
async fn head_after(reader: &Reader<'_>, header: &Arc<PrHeader>, number: u64) -> String {
    match reader.header(number, true).await {
        Ok(fresh) => fresh.head_sha.clone(),
        Err(failure) => {
            tracing::warn!(number, class = ?failure.class, "could not re-read the pr after a write");

            header.head_sha.clone()
        }
    }
}
