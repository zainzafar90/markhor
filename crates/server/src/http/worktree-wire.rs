use axum::http::HeaderMap;
use markhor_contract::worktree::{KeepReason, RemoveOutcome, WorktreeList, WorktreeRemoval};
use serde::Deserialize;

use crate::op_error::OpError;

/* an Accept media-type parameter the client names */
pub fn accepts(headers: &HeaderMap, param: &str) -> bool {
    headers.get_all("accept").iter().any(|value| {
        value.to_str().is_ok_and(|accept| {
            accept
                .split(',')
                .any(|media| media.split(';').skip(1).any(|part| part.trim() == param))
        })
    })
}

pub fn modern(headers: &HeaderMap) -> bool {
    accepts_either(headers, "markhor-worktrees=1", "zenro-worktrees=1")
        || ["x-markhor-worktrees", "x-zenro-worktrees"]
            .iter()
            .any(|name| headers.get(*name).is_some_and(|value| value == "1"))
}

/* the old zenro spelling stays accepted */
pub fn accepts_either(headers: &HeaderMap, current: &str, legacy: &str) -> bool {
    accepts(headers, current) || accepts(headers, legacy)
}

pub fn list_for_client(modern: bool, list: &mut WorktreeList) {
    if modern {
        return;
    }

    for status in &mut list.worktrees {
        if status.size_approx {
            status.size_bytes = None;
            status.size_approx = false;
        }
    }
}

pub fn reasons_for_client(modern: bool, reasons: &mut Vec<KeepReason>) {
    if modern {
        return;
    }

    for reason in reasons.iter_mut() {
        if matches!(reason, KeepReason::TerminalOpen | KeepReason::Shared) {
            *reason = KeepReason::RunActive;
        }
    }

    reasons.dedup();
}

pub fn removal_for_client(modern: bool, removal: &mut WorktreeRemoval) {
    if let RemoveOutcome::Kept { reasons } = &mut removal.outcome {
        reasons_for_client(modern, reasons);
    }
}

pub fn visible_event(modern: bool, envelope: &str) -> Result<bool, OpError> {
    if modern {
        return Ok(true);
    }

    #[derive(Deserialize)]
    struct Kind<'a> {
        #[serde(rename = "type", borrow)]
        kind: &'a str,
    }

    let event: Kind<'_> = serde_json::from_str(envelope)?;

    Ok(event.kind != "conversation.folder_changed")
}

#[cfg(test)]
#[path = "worktree-wire-tests.rs"]
mod tests;
