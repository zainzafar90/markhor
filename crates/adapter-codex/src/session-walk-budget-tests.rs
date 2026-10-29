use super::rollouts;

#[test]
fn an_oversized_directory_stops_the_walk_even_without_rollout_files() {
    let root = tempfile::tempdir().unwrap();
    let sessions = root.path().join("sessions");

    std::fs::create_dir(&sessions).unwrap();

    for index in 0..16_385 {
        std::fs::write(sessions.join(format!("junk-{index}")), "").unwrap();
    }

    let (found, truncated) = rollouts(root.path()).unwrap();

    assert!(found.is_empty());
    assert!(
        truncated,
        "non-rollout entries must consume the walk budget"
    );
}
