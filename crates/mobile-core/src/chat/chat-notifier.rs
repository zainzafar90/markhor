use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::ChatChange;
use crate::ffi::ffi_traits::ChatListener;

const WINDOW: Duration = Duration::from_millis(16);

type Slot = Arc<Mutex<Option<Arc<dyn ChatListener>>>>;

#[derive(Default)]
struct Pending {
    changes: Vec<ChatChange>,
    armed: bool,
}

struct Inner {
    handle: Handle,
    pending: Mutex<Pending>,
    tx: Mutex<Sender<ChatChange>>,
}

#[derive(Clone)]
pub struct ChatNotifier {
    inner: Arc<Inner>,
    slot: Slot,
}

impl ChatNotifier {
    pub fn new(handle: Handle) -> Result<Self, CoreError> {
        let (tx, rx) = channel::<ChatChange>();
        let slot: Slot = Arc::default();
        let reader = Arc::clone(&slot);

        std::thread::Builder::new()
            .name("zenro-chat-listener".to_owned())
            .spawn(move || {
                while let Ok(change) = rx.recv() {
                    let listener = reader
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .clone();

                    if let Some(listener) = listener {
                        listener.on_chat_change(change);
                    }
                }
            })
            .map_err(|error| CoreError::internal(format!("chat listener thread: {error}")))?;

        Ok(Self {
            inner: Arc::new(Inner {
                handle,
                pending: Mutex::default(),
                tx: Mutex::new(tx),
            }),
            slot,
        })
    }

    pub fn subscribe(&self, listener: Arc<dyn ChatListener>) {
        *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(listener);
    }

    pub fn notify(&self, change: ChatChange) {
        let mut pending = self
            .inner
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if !pending.changes.contains(&change) {
            pending.changes.push(change);
        }

        if std::mem::replace(&mut pending.armed, true) {
            return;
        }

        drop(pending);

        let inner = Arc::clone(&self.inner);

        self.inner.handle.spawn(async move {
            tokio::time::sleep(WINDOW).await;
            flush(&inner);
        });
    }
}

fn flush(inner: &Inner) {
    let changes = {
        let mut pending = inner.pending.lock().unwrap_or_else(PoisonError::into_inner);

        pending.armed = false;
        std::mem::take(&mut pending.changes)
    };
    let tx = inner.tx.lock().unwrap_or_else(PoisonError::into_inner);

    for change in changes {
        let _ = tx.send(change);
    }
}
