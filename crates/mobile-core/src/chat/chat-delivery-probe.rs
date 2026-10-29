use std::cell::RefCell;

use crate::session::session_core::Session;

type Probe = Box<dyn Fn(&Session)>;

thread_local! {
    static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
}

/* tests only: runs between the wake check and the hold */
pub fn on_gap(probe: impl Fn(&Session) + 'static) {
    PROBE.with(|slot| *slot.borrow_mut() = Some(Box::new(probe)));
}

pub fn in_gap(session: &Session) {
    PROBE.with(|slot| {
        if let Some(probe) = slot.borrow().as_ref() {
            probe(session);
        }
    });
}
