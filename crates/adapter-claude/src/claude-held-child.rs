use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};

use tokio::process::Child;

use crate::refresh_lock::RefreshLock;

/* dropped mid-refresh, it lives on until its group dies */
pub struct HeldChild {
    child: ManuallyDrop<Child>,
    refresh: RefreshLock,
}

impl HeldChild {
    pub fn new(child: Child, refresh: RefreshLock) -> Self {
        Self {
            child: ManuallyDrop::new(child),
            refresh,
        }
    }
}

impl Deref for HeldChild {
    type Target = Child;

    fn deref(&self) -> &Child {
        &self.child
    }
}

impl DerefMut for HeldChild {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.child
    }
}

impl Drop for HeldChild {
    fn drop(&mut self) {
        /* SAFETY: taken once, here; never used again */
        let child = unsafe { ManuallyDrop::take(&mut self.child) };

        self.refresh.retain_while_held(child);
    }
}
