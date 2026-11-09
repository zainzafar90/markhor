use std::collections::HashMap;
use std::sync::Mutex;

use axum::http::{HeaderMap, Method};

use crate::preview::landing::check_landing;
use crate::sync::poison_lock::lock;

const OWNERS_KEPT: usize = 32;

/* browser marks frame loads itself */
pub fn is_frame_navigation(method: &Method, headers: &HeaderMap) -> bool {
    method == Method::GET
        && sent(headers, "sec-fetch-dest", "iframe")
        && sent(headers, "sec-fetch-mode", "navigate")
}

fn sent(headers: &HeaderMap, name: &str, wanted: &str) -> bool {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == wanted)
}

/* a page's own nested frame is same-origin without a click */
pub fn is_top_frame_navigation(headers: &HeaderMap) -> bool {
    !sent(headers, "sec-fetch-site", "same-origin") || sent(headers, "sec-fetch-user", "?1")
}

/* memory only; one location per owner, read by the signed-in app */
#[derive(Default)]
pub struct FramePath {
    held: Mutex<HashMap<Option<String>, String>>,
}

impl FramePath {
    /* never store what a ticket refuses */
    pub fn note(&self, owner: Option<&str>, path_and_query: &str) {
        if check_landing(path_and_query).is_err() {
            return;
        }

        let mut held = lock(&self.held);
        let key = owner.map(str::to_owned);

        if held.len() >= OWNERS_KEPT && !held.contains_key(&key) {
            held.clear();
        }

        held.insert(key, path_and_query.to_owned());
    }

    pub fn current(&self, owner: Option<&str>) -> Option<String> {
        lock(&self.held).get(&owner.map(str::to_owned)).cloned()
    }
}

#[cfg(test)]
#[path = "preview-frame-nav-tests.rs"]
mod tests;
