use super::*;

#[test]
fn a_rejected_exec_can_retry_but_other_errors_cannot() {
    let deadline = Instant::now() + Duration::from_secs(1);

    assert!(retry_delay(&io::ErrorKind::ExecutableFileBusy.into(), deadline).is_some());

    for kind in [io::ErrorKind::NotFound, io::ErrorKind::PermissionDenied] {
        assert!(retry_delay(&kind.into(), deadline).is_none());
    }

    assert!(retry_delay(&io::ErrorKind::ExecutableFileBusy.into(), Instant::now()).is_none());
}

#[tokio::test]
async fn persistent_writers_cannot_extend_the_spawn_deadline() {
    let started = Instant::now();
    let deadline = started + Duration::from_millis(50);
    let result: io::Result<()> =
        spawn_async(|| Err(io::ErrorKind::ExecutableFileBusy.into()), deadline).await;

    assert_eq!(
        result.unwrap_err().kind(),
        io::ErrorKind::ExecutableFileBusy
    );
    assert!(started.elapsed() >= Duration::from_millis(50));
    assert!(started.elapsed() < Duration::from_secs(1));
}
