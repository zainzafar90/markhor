#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::require_confirmation;

#[test]
fn typed_confirmation_requires_the_exact_branch() {
    for confirmation in [None, Some(""), Some("remove"), Some("markhor/other")] {
        assert!(require_confirmation("markhor/my-work", confirmation).is_err());
    }

    assert!(require_confirmation("markhor/my-work", Some("markhor/my-work")).is_ok());
}
