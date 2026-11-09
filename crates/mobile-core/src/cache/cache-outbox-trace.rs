use std::cell::Cell;
use std::ops::{Deref, DerefMut};
use std::sync::MutexGuard;

use crate::cache::cache_outbox::State;

thread_local! {
    static HELD: Cell<usize> = const { Cell::new(0) };
}

/* outbox lock guard that counts holds on this thread */
pub(crate) struct TracedGuard<'a>(pub(crate) MutexGuard<'a, State>);

impl<'a> TracedGuard<'a> {
    pub(crate) fn new(inner: MutexGuard<'a, State>) -> Self {
        HELD.with(|held| held.set(held.get() + 1));

        Self(inner)
    }
}

impl Deref for TracedGuard<'_> {
    type Target = State;

    fn deref(&self) -> &State {
        &self.0
    }
}

impl DerefMut for TracedGuard<'_> {
    fn deref_mut(&mut self) -> &mut State {
        &mut self.0
    }
}

impl Drop for TracedGuard<'_> {
    fn drop(&mut self) {
        HELD.with(|held| held.set(held.get() - 1));
    }
}

/* lock order is deliveries, then outbox, never back */
pub(crate) fn assert_outbox_free() {
    assert_eq!(
        HELD.with(Cell::get),
        0,
        "deliveries taken while the outbox lock is held"
    );
}
