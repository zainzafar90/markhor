use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_records_chat::ChatChangeSet;

pub const WINDOW: Duration = Duration::from_millis(16);

impl ChatChangeSet {
    pub fn merge(&mut self, other: Self) {
        self.rows |= other.rows;
        self.header |= other.header;
        self.composer |= other.composer;
        self.settings |= other.settings;
    }

    pub fn any(&self) -> bool {
        self.rows || self.header || self.composer || self.settings
    }

    pub fn of(change: ChatChange) -> Self {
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

pub const NONE: ChatChangeSet = ChatChangeSet {
    rows: false,
    header: false,
    composer: false,
    settings: false,
};

/* held back until the 16 ms window closes, then until delivered */
pub struct Lane {
    pub pending: ChatChangeSet,
    pub ready: ChatChangeSet,
    pub armed: bool,
    pub closed: bool,
    /* when the listener last returned */
    pub last: Option<Instant>,
}

pub struct Sub {
    pub lane: Mutex<Lane>,
    pub wake: Condvar,
}

impl Sub {
    pub fn lane(&self) -> MutexGuard<'_, Lane> {
        self.lane.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn close(&self) {
        self.lane().closed = true;
        self.wake.notify_all();
    }

    pub fn flush(&self) {
        let mut lane = self.lane();
        let pending = std::mem::replace(&mut lane.pending, NONE);

        lane.armed = false;
        lane.ready.merge(pending);
        self.wake.notify_one();
    }

    pub fn next(&self) -> Option<ChatChangeSet> {
        let mut lane = self.lane();

        while !lane.ready.any() && !lane.closed {
            lane = self.wake.wait(lane).unwrap_or_else(PoisonError::into_inner);
        }

        /* at least one window after the last callback returned */
        while let Some(wait) = lane
            .last
            .and_then(|last| WINDOW.checked_sub(last.elapsed()))
        {
            if lane.closed {
                break;
            }

            lane = self
                .wake
                .wait_timeout(lane, wait)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }

        if lane.closed {
            return None;
        }

        Some(std::mem::replace(&mut lane.ready, NONE))
    }
}
