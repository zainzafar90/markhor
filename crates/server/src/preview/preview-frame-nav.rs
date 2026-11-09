use std::sync::Mutex;

use axum::http::{HeaderMap, Method};

use crate::preview::landing::check_landing;
use crate::sync::poison_lock::lock;

/* browser marks frame loads itself */
pub fn is_frame_navigation(method: &Method, headers: &HeaderMap) -> bool {
    let sent = |name: &str, wanted: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value == wanted)
    };

    method == Method::GET && sent("sec-fetch-dest", "iframe") && sent("sec-fetch-mode", "navigate")
}

/* memory only; read by the signed-in app */
#[derive(Default)]
pub struct FramePath {
    held: Mutex<Option<String>>,
}

impl FramePath {
    /* never store what a ticket refuses */
    pub fn note(&self, path_and_query: &str) {
        if check_landing(path_and_query).is_ok() {
            *lock(&self.held) = Some(path_and_query.to_owned());
        }
    }

    pub fn current(&self) -> Option<String> {
        lock(&self.held).clone()
    }
}

#[cfg(test)]
#[path = "preview-frame-nav-tests.rs"]
mod tests;
