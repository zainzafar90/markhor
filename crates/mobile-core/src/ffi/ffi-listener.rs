/* Derived from Zeron (MIT, © 2026 Wing) */
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_traits::ClientListener;

const WINDOW: Duration = Duration::from_millis(16);

#[derive(Default)]
struct Pending {
    scopes: Vec<ChangeScope>,
    armed: bool,
}

/* one listener call per scope per 16 ms, however many changes */
#[derive(Clone)]
pub struct Notifier {
    listener: Arc<dyn ClientListener>,
    handle: Handle,
    pending: Arc<Mutex<Pending>>,
}

impl Notifier {
    pub fn new(listener: Arc<dyn ClientListener>, handle: Handle) -> Self {
        Self {
            listener,
            handle,
            pending: Arc::default(),
        }
    }

    pub fn notify(&self, scope: ChangeScope) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);

        if !pending.scopes.contains(&scope) {
            pending.scopes.push(scope);
        }

        if std::mem::replace(&mut pending.armed, true) {
            return;
        }

        drop(pending);
        self.handle.spawn(self.clone().flush());
    }

    async fn flush(self) {
        tokio::time::sleep(WINDOW).await;

        let scopes = {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);

            pending.armed = false;
            std::mem::take(&mut pending.scopes)
        };

        for scope in scopes {
            self.listener.on_change(scope);
        }
    }
}

#[cfg(test)]
#[path = "ffi-listener-tests.rs"]
mod tests;
