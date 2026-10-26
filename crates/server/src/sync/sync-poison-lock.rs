use std::sync::{Mutex, MutexGuard};

/* a panicked holder must not wedge later callers */
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

#[cfg(test)]
#[path = "sync-poison-lock-tests.rs"]
mod tests;
