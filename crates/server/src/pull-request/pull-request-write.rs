use std::sync::Arc;

use markhor_contract::ids::EnvironmentId;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::PrPart;
use markhor_contract::pull_request_write::{PrWrite, PrWriteReply, PrWriteRequest};

use crate::op_error::OpError;
use crate::pull_request::event::announce_parts;
use crate::pull_request::read::Reader;
use crate::pull_request::repo::Scope;
use crate::pull_request::state::PrCaches;
use crate::pull_request::write_auto_merge::auto_merge;
use crate::pull_request::write_check::check_write;
use crate::pull_request::write_host::{host_action, is_host_action};
use crate::pull_request::write_reaction::react;
use crate::pull_request::write_remark::remark;
use crate::pull_request::write_rerun::{failing_runs, rerun_all};
use crate::pull_request::write_send::{Target, send};
use crate::pull_request::write_sent::discard_sent_draft;
use crate::pull_request::write_stop::{WriteStop, require_head};
use crate::pull_request::write_thread::require_own_thread;
use crate::store::handle::Store;

pub struct Writer<'a> {
    pub scope: Scope<'a>,
    pub caches: &'a PrCaches,
    pub store: &'a Store,
    pub env: EnvironmentId,
}

pub fn parts_of(write: &PrWrite) -> Vec<PrPart> {
    match write {
        PrWrite::Comment { .. }
        | PrWrite::Reply { .. }
        | PrWrite::Resolve { .. }
        | PrWrite::React { .. }
        | PrWrite::Reaction { .. }
        | PrWrite::EditComment { .. } => vec![PrPart::Conversation],
        PrWrite::Review { .. } => vec![PrPart::Header, PrPart::Conversation],
        PrWrite::ApproveWorkflows {} => vec![PrPart::Checks],
        PrWrite::UpdateBranch {} => vec![PrPart::Header, PrPart::Checks],
        PrWrite::Edit { .. }
        | PrWrite::DeleteBranch {}
        | PrWrite::Revert {}
        | PrWrite::Ready { .. }
        | PrWrite::Open { .. }
        | PrWrite::Labels { .. }
        | PrWrite::Reviewers { .. }
        | PrWrite::AutoMerge { .. } => vec![PrPart::Header],
        PrWrite::Rerun {} => vec![PrPart::Checks],
    }
}

/* never retried; caller rereads the PR first */
pub async fn write_pr(
    writer: &Writer<'_>,
    request: &PrWriteRequest,
) -> Result<PrWriteReply, WriteStop> {
    check_write(&request.write)?;

    let reader = Reader {
        scope: writer.scope,
        caches: writer.caches,
    };
    let header = reader.header(request.number, true).await?;

    require_head(&header.head_sha, &request.head)?;

    if matches!(request.write, PrWrite::Rerun {}) {
        return rerun(writer, &reader, &header, request).await;
    }

    let target = Target {
        scope: writer.scope,
        number: request.number,
        head: &request.head,
    };

    if is_host_action(&request.write) {
        if let Err(stop) = host_action(&target, &header, &request.write).await {
            /* started approvals are announced despite later failures */
            if matches!(stop, WriteStop::Partial { .. }) {
                settle(writer, &header, request).await;
            }

            return Err(stop);
        }

        return Ok(settle(writer, &header, request).await);
    }

    require_own_thread(&reader, request.number, &request.write).await?;

    match &request.write {
        PrWrite::React { .. } | PrWrite::EditComment { .. } => {
            remark(&target, &reader, &request.write).await?;
        }
        PrWrite::Reaction { .. } => react(&target, &reader, &request.write).await?,
        PrWrite::AutoMerge { enabled, method } => {
            let (scope, store) = (writer.scope, writer.store);

            auto_merge(
                scope,
                store,
                request.number,
                &request.head,
                *enabled,
                *method,
            )
            .await?;
        }
        _ => send(&target, &request.write).await?,
    }

    Ok(settle(writer, &header, request).await)
}

async fn rerun(
    writer: &Writer<'_>,
    reader: &Reader<'_>,
    header: &Arc<PrHeader>,
    request: &PrWriteRequest,
) -> Result<PrWriteReply, WriteStop> {
    let checks = reader.checks(request.number, true).await?;

    require_head(&checks.checks.head_sha, &request.head)?;

    let ids = failing_runs(&checks.checks, header)?;
    let (started, result) = rerun_all(writer.scope, &ids).await;

    if started == 0 {
        result?;

        return Err(OpError::invalid("no run was started").into());
    }

    /* started runs are announced despite later failures */
    let reply = settle(writer, header, request).await;

    result.map_err(|failure| WriteStop::Partial { started, failure })?;

    Ok(reply)
}

/* a landed write never becomes a failure */
async fn settle(
    writer: &Writer<'_>,
    header: &Arc<PrHeader>,
    request: &PrWriteRequest,
) -> PrWriteReply {
    let changed = parts_of(&request.write);

    writer
        .caches
        .forget_parts(writer.scope, request.number, &changed);

    let dropped = discard_sent_draft(
        writer.store,
        writer.scope.repo,
        request.number,
        &request.write,
        request.draft_revision,
    )
    .await;

    if let Err(error) = dropped {
        tracing::warn!(number = request.number, %error, "could not drop a sent pr draft");
    }

    let reply = PrWriteReply {
        environment_id: writer.env,
        number: request.number,
        head: header.head_sha.clone(),
        changed,
    };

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
