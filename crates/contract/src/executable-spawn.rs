use std::io;
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_millis(10);

/* exec rejected the attempt; no command ran */
fn retry_delay(error: &io::Error, deadline: Instant) -> Option<Duration> {
    if error.kind() != io::ErrorKind::ExecutableFileBusy {
        return None;
    }

    let remaining = deadline.saturating_duration_since(Instant::now());

    (!remaining.is_zero()).then_some(RETRY.min(remaining))
}

pub fn spawn<T>(mut attempt: impl FnMut() -> io::Result<T>, deadline: Instant) -> io::Result<T> {
    loop {
        match attempt() {
            Err(error) => match retry_delay(&error, deadline) {
                Some(delay) => std::thread::sleep(delay),
                None => return Err(error),
            },
            result => return result,
        }
    }
}

pub async fn spawn_async<T>(
    mut attempt: impl FnMut() -> io::Result<T>,
    deadline: Instant,
) -> io::Result<T> {
    loop {
        match attempt() {
            Err(error) => match retry_delay(&error, deadline) {
                Some(delay) => tokio::time::sleep(delay).await,
                None => return Err(error),
            },
            result => return result,
        }
    }
}

#[cfg(test)]
#[path = "executable-spawn-tests.rs"]
mod tests;
