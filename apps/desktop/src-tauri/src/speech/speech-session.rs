use std::collections::HashMap;
use std::sync::Mutex;

use tauri::async_runtime::JoinHandle;

use crate::speech::event::{Failure, Reason};
use crate::sync::poison_lock::lock;

/* one mic, so one take at a time */
#[derive(Default)]
pub struct Speech {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    next: u64,
    active: Option<Active>,
    /* bumped whenever a window's page is replaced or gone */
    pages: HashMap<String, u64>,
    backstop: Option<JoinHandle<()>>,
}

/* the window that asked; its label ends the take */
struct Active {
    id: u64,
    owner: String,
}

/* what a take is tied to: its id and the page it started in */
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lease {
    pub id: u64,
    pub page: u64,
}

impl Inner {
    fn page_of(&self, owner: &str) -> u64 {
        self.pages.get(owner).copied().unwrap_or_default()
    }

    fn holds(&self, id: u64) -> bool {
        self.active.as_ref().is_some_and(|held| held.id == id)
    }
}

impl Speech {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    /* the id that marks this take's events */
    pub fn begin(&self, owner: &str) -> Result<Lease, Failure> {
        let mut inner = self.lock();

        if inner.active.is_some() {
            return Err(Failure::new(Reason::Busy, "Dictation is already listening"));
        }

        inner.next += 1;
        inner.active = Some(Active {
            id: inner.next,
            owner: owner.to_owned(),
        });
        Ok(Lease {
            id: inner.next,
            page: inner.page_of(owner),
        })
    }

    /* false once the window's page was replaced or closed */
    pub fn in_page(&self, owner: &str, page: u64) -> bool {
        self.lock().page_of(owner) == page
    }

    /* late events from an ended take are dropped */
    pub fn is_current(&self, id: u64) -> bool {
        self.lock().holds(id)
    }

    /* a page can only touch the take it started */
    pub fn current_for(&self, owner: &str) -> Option<u64> {
        let inner = self.lock();

        inner
            .active
            .as_ref()
            .filter(|held| held.owner == owner)
            .map(|held| held.id)
    }

    /* the window closed, left its page or lost its renderer */
    pub fn end_for(&self, owner: &str) -> Option<u64> {
        *self.lock().pages.entry(owner.to_owned()).or_default() += 1;

        let id = self.current_for(owner)?;

        self.finish(id).then_some(id)
    }

    /* a take that already ended needs no backstop */
    pub fn hold_backstop(&self, id: u64, backstop: JoinHandle<()>) {
        let mut inner = self.lock();

        if inner.holds(id) {
            inner.backstop = Some(backstop);
        } else {
            backstop.abort();
        }
    }

    /* true only for the call that ended it */
    pub fn finish(&self, id: u64) -> bool {
        let mut inner = self.lock();

        if inner.holds(id) {
            inner.active = None;

            if let Some(backstop) = inner.backstop.take() {
                backstop.abort();
            }

            return true;
        }

        false
    }
}

#[cfg(test)]
#[path = "speech-session-tests.rs"]
mod tests;
