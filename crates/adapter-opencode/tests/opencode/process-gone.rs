use std::time::{Duration, Instant};

/* zombies count until reaped, so poll */
async fn gone(check: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(30);

    while Instant::now() < deadline {
        if check() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

pub async fn group_gone(group: i32) -> bool {
    gone(|| unsafe { libc::killpg(group, 0) } != 0).await
}

pub async fn process_gone(pid: i32) -> bool {
    gone(|| unsafe { libc::kill(pid, 0) } != 0).await
}
