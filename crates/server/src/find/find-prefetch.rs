use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/* a slow disk must not stall find */
const BUDGET: Duration = Duration::from_millis(250);

const CHUNK_BYTES: usize = 1 << 20;

/* one big read beats serial page-ins */
pub fn prefetch_once(path: Option<&Path>) {
    static DONE: AtomicBool = AtomicBool::new(false);

    let Some(path) = path else {
        return;
    };

    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }

    if let Err(error) = read_through(path) {
        tracing::warn!(%error, "find prefetch stopped");
    }
}

fn read_through(path: &Path) -> std::io::Result<()> {
    let mut file = File::open(path)?;
    let mut chunk = vec![0_u8; CHUNK_BYTES];
    let started = Instant::now();

    while file.read(&mut chunk)? > 0 && started.elapsed() < BUDGET {}

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_an_error_not_a_panic() {
        assert!(read_through(Path::new("/nonexistent/markhor.sqlite3")).is_err());
    }

    #[test]
    fn a_small_file_reads_through() {
        let path = std::env::temp_dir().join("find-prefetch-test.bin");

        std::fs::write(&path, vec![1_u8; CHUNK_BYTES + 5]).expect("write");

        let read = read_through(&path);

        std::fs::remove_file(&path).expect("remove");
        assert!(read.is_ok());
    }
}
