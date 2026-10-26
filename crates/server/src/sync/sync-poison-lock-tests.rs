use std::sync::{Arc, Mutex};

use super::lock;

#[test]
fn a_poisoned_mutex_still_locks() {
    let shared = Arc::new(Mutex::new(1));
    let holder = shared.clone();
    let panicked = std::thread::spawn(move || {
        let _guard = holder.lock().unwrap();

        panic!("poison the lock");
    })
    .join();

    assert!(panicked.is_err());
    assert_eq!(*lock(&shared), 1);
}
