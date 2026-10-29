#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::require_confirmation;

#[test]
fn typed_confirmation_requires_the_exact_branch() {
    for confirmation in [None, Some(""), Some("remove"), Some("zenro/other")] {
        assert!(require_confirmation("zenro/my-work", confirmation).is_err());
    }

    assert!(require_confirmation("zenro/my-work", Some("zenro/my-work")).is_ok());
}
