#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::worktree_cleanup::{CleanupReport, CleanupRequest};
use serde_json::json;

#[test]
fn omitted_selection_keeps_legacy_cleanup_and_empty_selection_removes_nothing() {
    let legacy: CleanupRequest = serde_json::from_value(json!({ "dry_run": false })).unwrap();
    let empty: CleanupRequest =
        serde_json::from_value(json!({ "dry_run": false, "ids": [] })).unwrap();

    assert_eq!(legacy.ids, None);
    assert_eq!(empty.ids, Some(Vec::new()));
    assert_eq!(
        serde_json::to_value(legacy).unwrap(),
        json!({ "dry_run": false })
    );
}

#[test]
fn old_cleanup_reports_have_no_skipped_ids() {
    let report: CleanupReport = serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-00000000e001",
        "dry_run": true,
        "removed": [],
        "kept": [],
    }))
    .unwrap();

    assert!(report.skipped.is_empty());
    assert!(
        serde_json::to_value(report)
            .unwrap()
            .get("skipped")
            .is_none()
    );
}
