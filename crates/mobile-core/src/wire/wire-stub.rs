use std::sync::{Arc, Mutex, PoisonError};

use crate::wire::wire_request::{Reply, Request};

type Script = dyn Fn(&Request, usize) -> Result<Reply, String> + Send + Sync;

/* a scripted server for tests: no sockets, no real clock */
pub struct Stub {
    script: Arc<Script>,
    pub seen: Arc<Mutex<Vec<Request>>>,
}

impl Stub {
    pub fn new(
        script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            script: Arc::new(script),
            seen: Arc::default(),
        }
    }

    pub fn send(&self, request: &Request) -> Result<Reply, String> {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);

        seen.push(request.clone());

        (self.script)(request, seen.len())
    }
}

pub fn ok(body: &str) -> Result<Reply, String> {
    Ok(Reply {
        status: 200,
        body: body.to_owned(),
        retry_after_ms: None,
    })
}

pub fn gone(status: u16) -> Result<Reply, String> {
    Ok(Reply {
        status,
        body: String::new(),
        retry_after_ms: None,
    })
}
