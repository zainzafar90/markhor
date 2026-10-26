use std::sync::{Mutex, MutexGuard};

/* a panicked holder must not wedge later callers */
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn a_poisoned_mutex_still_locks() {
        let shared = Arc::new(Mutex::new(1));
        let holder = shared.clone();
        let panicked = std::thread::spawn(move || {
            let _guard = holder.lock();

            panic!("poison the lock");
        })
        .join();

        assert!(panicked.is_err());
        assert_eq!(*lock(&shared), 1);
    }
}
