use super::*;

fn uploading(sent: u64, total: u64) -> UploadPhase {
    UploadPhase::Uploading { sent, total }
}

#[test]
fn uploading_reports_a_fraction_and_unknown_size_none() {
    assert_eq!(uploading(50, 100).fraction(), Some(0.5));
    assert_eq!(uploading(5, 0).fraction(), None);
    assert_eq!(UploadPhase::Ready.fraction(), Some(1.0));
}

#[test]
fn a_failed_image_has_no_fraction_and_is_not_settled() {
    let failed = UploadPhase::Failed {
        reason: "offline".into(),
    };

    assert_eq!(failed.fraction(), None);
    assert!(!failed.settled());
    assert!(UploadPhase::Ready.settled());
    assert!(!uploading(1, 2).settled());
}

#[test]
fn progress_never_moves_back_or_past_the_end() {
    let now = uploading(60, 100);

    assert_eq!(advanced(&now, 20, 100), uploading(60, 100));
    assert_eq!(advanced(&now, 900, 100), uploading(100, 100));
}

#[test]
fn a_retry_after_failure_starts_from_the_new_report() {
    let failed = UploadPhase::Failed { reason: "x".into() };

    assert_eq!(advanced(&failed, 10, 100), uploading(10, 100));
}
