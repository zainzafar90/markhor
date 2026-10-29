use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::ChatChangeSet;
use crate::ffi::ffi_traits::ChatListener;

const WINDOW: Duration = Duration::from_millis(16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatChange {
    Rows,
    Header,
    Composer,
    Settings,
}

impl ChatChangeSet {
    fn merge(&mut self, other: Self) {
        self.rows |= other.rows;
        self.header |= other.header;
        self.composer |= other.composer;
        self.settings |= other.settings;
    }

    fn any(&self) -> bool {
        self.rows || self.header || self.composer || self.settings
    }

    fn of(change: ChatChange) -> Self {
        Self {
            rows: change == ChatChange::Rows,
            header: change == ChatChange::Header,
            composer: change == ChatChange::Composer,
            settings: change == ChatChange::Settings,
        }
    }

    pub fn all() -> Self {
        Self {
            rows: true,
            header: true,
            composer: true,
            settings: true,
        }
    }
}

const NONE: ChatChangeSet = ChatChangeSet {
    rows: false,
    header: false,
    composer: false,
    settings: false,
};

/* held back until the 16 ms window closes, then until delivered */
struct Lane {
    pending: ChatChangeSet,
    ready: ChatChangeSet,
    armed: bool,
    closed: bool,
}

pub struct Sub {
    lane: Mutex<Lane>,
    wake: Condvar,
}

impl Sub {
    fn lane(&self) -> MutexGuard<'_, Lane> {
        self.lane.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn close(&self) {
        self.lane().closed = true;
        self.wake.notify_all();
    }

    fn flush(&self) {
        let mut lane = self.lane();
        let pending = std::mem::replace(&mut lane.pending, NONE);

        lane.armed = false;
        lane.ready.merge(pending);
        self.wake.notify_one();
    }

    fn next(&self) -> Option<ChatChangeSet> {
        let mut lane = self.lane();

        while !lane.ready.any() && !lane.closed {
            lane = self.wake.wait(lane).unwrap_or_else(PoisonError::into_inner);
        }

        if lane.closed {
            return None;
        }

        Some(std::mem::replace(&mut lane.ready, NONE))
    }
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
            }),
            wake: Condvar::new(),
        });
        let worker = Arc::clone(&sub);

        std::thread::Builder::new()
            .name("zenro-chat-listener".to_owned())
            .spawn(move || {
                while let Some(changes) = worker.next() {
                    listener.on_chat_change(changes);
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
