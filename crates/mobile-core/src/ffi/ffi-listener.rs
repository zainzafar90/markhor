/* Derived from Zeron (MIT, © 2026 Wing) */
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_traits::ClientListener;

const WINDOW: Duration = Duration::from_millis(16);

#[derive(Default)]
struct Pending {
    scopes: Vec<ChangeScope>,
    armed: bool,
}

#[derive(Default)]
struct Queue {
    scopes: Vec<ChangeScope>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

impl Shared {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn push(&self, scope: ChangeScope) {
        let mut queue = self.queue();

        if queue.closed {
            return;
        }

        if queue.closed {
            return;
        }

        if !queue.scopes.contains(&scope) {
            queue.scopes.push(scope);
        }

        self.wake.notify_one();
    }

    fn next(&self) -> Option<ChangeScope> {
        let mut queue = self.queue();

        while queue.scopes.is_empty() && !queue.closed {
            queue = self
                .wake
                .wait(queue)
                .unwrap_or_else(PoisonError::into_inner);
        }

        (!queue.scopes.is_empty()).then(|| queue.scopes.remove(0))
    }
}

struct Closer(Arc<Shared>);

impl Drop for Closer {
    fn drop(&mut self) {
        self.0.queue().closed = true;
        self.0.wake.notify_all();
    }
}

#[derive(Clone)]
pub struct Notifier {
    handle: Handle,
    pending: Arc<Mutex<Pending>>,
    shared: Arc<Shared>,
    _closer: Arc<Closer>,
}

impl Notifier {
    pub fn new(listener: Arc<dyn ClientListener>, handle: Handle) -> Result<Self, CoreError> {
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);

        std::thread::Builder::new()
            .name("markhor-listener".to_owned())
            .spawn(move || {
                while let Some(scope) = worker.next() {
                    listener.on_change(scope);
                }
            })
            .map_err(|error| CoreError::internal(format!("listener thread: {error}")))?;

        Ok(Self {
            handle,
            pending: Arc::default(),
            _closer: Arc::new(Closer(Arc::clone(&shared))),
            shared,
        })
    }

    /* drops the listener: the worker ends and later changes are ignored */
    pub fn release(&self) {
        self.shared.queue().closed = true;
        self.shared.queue().scopes.clear();
        self.shared.wake.notify_all();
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
            self.shared.push(scope);
        }
    }

    #[cfg(test)]
    fn waiting(&self) -> usize {
        self.shared.queue().scopes.len()
    }
}

#[cfg(test)]
#[path = "ffi-listener-tests.rs"]
mod tests;
