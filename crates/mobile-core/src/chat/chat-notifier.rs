use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::ChatChangeSet;
use crate::ffi::ffi_traits::ChatListener;

use crate::chat::chat_notifier_lane::{Lane, NONE, Sub, WINDOW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatChange {
    Rows,
    Header,
    Composer,
    Settings,
}

pub struct ChatNotifier {
    handle: Handle,
    subs: Mutex<Vec<Arc<Sub>>>,
}

#[derive(uniffi::Object)]
pub struct ChatSubscription {
    sub: Arc<Sub>,
}

#[uniffi::export]
impl ChatSubscription {
    /* also runs when the object is dropped */
    pub fn cancel(&self) {
        self.sub.close();
    }
}

impl Drop for ChatSubscription {
    fn drop(&mut self) {
        self.sub.close();
    }
}

impl ChatNotifier {
    pub fn new(handle: Handle) -> Self {
        Self {
            handle,
            subs: Mutex::default(),
        }
    }

    fn subs(&self) -> MutexGuard<'_, Vec<Arc<Sub>>> {
        self.subs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn subscribe(
        &self,
        listener: Arc<dyn ChatListener>,
    ) -> Result<Arc<ChatSubscription>, CoreError> {
        let sub = Arc::new(Sub {
            lane: Mutex::new(Lane {
                pending: NONE,
                ready: ChatChangeSet::all(),
                armed: false,
                closed: false,
                last: None,
            }),
            wake: Condvar::new(),
        });
        let worker = Arc::clone(&sub);

        std::thread::Builder::new()
            .name("markhor-chat-listener".to_owned())
            .spawn(move || {
                while let Some(changes) = worker.next() {
                    listener.on_chat_change(changes);
                    worker.lane().last = Some(std::time::Instant::now());
                }
            })
            .map_err(|error| CoreError::internal(format!("chat listener thread: {error}")))?;

        let mut subs = self.subs();

        subs.retain(|each| !each.lane().closed);
        subs.push(Arc::clone(&sub));

        Ok(Arc::new(ChatSubscription { sub }))
    }

    pub fn notify(&self, change: ChatChange) {
        for sub in self.subs().iter() {
            let mut lane = sub.lane();

            if lane.closed {
                continue;
            }

            lane.pending.merge(ChatChangeSet::of(change));

            if std::mem::replace(&mut lane.armed, true) {
                continue;
            }

            let timer = Arc::clone(sub);

            self.handle.spawn(async move {
                tokio::time::sleep(WINDOW).await;
                timer.flush();
            });
        }
    }
}

impl Drop for ChatNotifier {
    fn drop(&mut self) {
        self.subs().iter().for_each(|sub| sub.close());
    }
}

#[cfg(test)]
#[path = "chat-notifier-tests.rs"]
mod tests;
