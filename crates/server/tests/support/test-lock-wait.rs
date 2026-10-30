use std::fs::OpenOptions;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

const LOCK_FILE: &str = "markhor.lock";
const LOCK_WAIT: Duration = Duration::from_secs(10);
const LOCK_POLL: Duration = Duration::from_millis(20);

/* in-process crashes release the lock late */
pub fn wait_for_free_lock(data_dir: &Path) {
    let path = data_dir.join(LOCK_FILE);
    let deadline = Instant::now() + LOCK_WAIT;

    while Instant::now() < deadline {
        let Ok(file) = OpenOptions::new().write(true).open(&path) else {
            return;
        };

        if file.try_lock().is_ok() {
            return;
        }

        sleep(LOCK_POLL);
    }
}
