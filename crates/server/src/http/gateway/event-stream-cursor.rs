use axum::http::HeaderMap;
use markhor_contract::ids::Seq;

use crate::store::open::EnvironmentMeta;

/* a stale or foreign cursor must reload */
pub fn resync_reason(
    meta: EnvironmentMeta,
    generation: Option<u64>,
    after: Seq,
    head: Seq,
) -> Option<&'static str> {
    if generation.is_some_and(|generation| generation != meta.journal_generation) {
        return Some("journal generation changed");
    }

    if after > head {
        return Some("cursor is ahead of the journal");
    }

    None
}

pub fn cursor_from(headers: &HeaderMap, after: Option<u64>) -> Result<Seq, &'static str> {
    match headers.get("last-event-id") {
        Some(value) => value
            .to_str()
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .ok_or("Last-Event-ID must be a seq"),
        None => after.ok_or("after or Last-Event-ID is required"),
    }
}
