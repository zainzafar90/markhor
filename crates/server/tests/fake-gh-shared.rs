#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::fake_gh::install_fake_gh;

/* a new executable per world costs a serial macOS vetting each */
#[test]
fn every_world_runs_the_same_vetted_fake_tools() {
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (one, two) = (
        install_fake_gh(first.path()),
        install_fake_gh(second.path()),
    );

    for tool in ["gh", "gh-write", "git"] {
        let in_first = std::fs::canonicalize(first.path().join("fakebin").join(tool)).unwrap();
        let in_second = std::fs::canonicalize(second.path().join("fakebin").join(tool)).unwrap();

        assert_eq!(in_first, in_second, "{tool} is copied per world");
    }

    assert_ne!(one.state, two.state);
}

#[test]
fn removing_one_worlds_gh_leaves_the_other_worlds_gh() {
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());

    install_fake_gh(first.path());
    install_fake_gh(second.path());
    std::fs::remove_file(first.path().join("fakebin/gh")).unwrap();

    assert!(second.path().join("fakebin/gh").exists());
}
