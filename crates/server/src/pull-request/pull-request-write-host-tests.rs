use super::*;

#[test]
fn a_branch_name_must_be_plain_enough_to_join_a_path() {
    for good in ["feature/x", "fix_1.2", "a-b"] {
        assert!(branch_ok(good), "{good}");
    }

    for bad in [
        "", "-x", "/a", ".a", "a..b", "a//b", "a/", "x.lock", "a b", "a?b", "a%2f",
    ] {
        assert!(!branch_ok(bad), "{bad}");
    }
}
