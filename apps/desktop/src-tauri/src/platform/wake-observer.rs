use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{NSWorkspace, NSWorkspaceDidWakeNotification};
use objc2_foundation::{NSNotification, NSOperationQueue};

/* event driven; no timer while hidden */
pub fn on_wake(callback: impl Fn() + 'static) {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    let block = RcBlock::new(move |_note: NonNull<NSNotification>| callback());
    let queue = NSOperationQueue::mainQueue();

    /* SAFETY: main queue; observer lives forever */
    let observer = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidWakeNotification),
            None,
            Some(&queue),
            &block,
        )
    };

    std::mem::forget(observer);
}
