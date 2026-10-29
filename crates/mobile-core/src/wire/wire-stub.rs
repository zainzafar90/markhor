use std::sync::{Arc, Mutex, PoisonError};

use crate::wire::wire_request::{Reply, Request};

type Script = dyn Fn(&Request, usize) -> Result<Reply, String> + Send + Sync;

/* a scripted server for tests: no sockets, no real clock */
pub struct Stub {
    script: Arc<Script>,
    pub seen: Arc<Mutex<Vec<Request>>>,
    pub file: Option<Vec<u8>>,
    before_fetch: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Stub {
    pub fn new(
        script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            script: Arc::new(script),
            seen: Arc::default(),
            file: None,
            before_fetch: None,
        }
    }

    pub fn serving(mut self, bytes: &[u8]) -> Self {
        self.file = Some(bytes.to_vec());

        self
    }

    /* runs once the download starts, before any byte is delivered */
    pub fn on_fetch(mut self, hook: impl Fn() + Send + Sync + 'static) -> Self {
        self.before_fetch = Some(Arc::new(hook));

        self
    }

    pub fn fetch(
        &self,
        sink: &mut (dyn FnMut(&[u8]) -> Result<(), String> + Send),
    ) -> Result<u16, String> {
        let bytes = self.file.as_ref().ok_or("no file in the stub")?;

        if let Some(hook) = &self.before_fetch {
            hook();
        }

        sink(bytes)?;

        Ok(200)
    }

    pub fn send(&self, request: &Request) -> Result<Reply, String> {
        let count = {
            let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);

            seen.push(request.clone());
            seen.len()
        };

        (self.script)(request, count)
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
