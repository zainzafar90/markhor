#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn the_base_is_the_v2_line_under_the_cgroup_root() {
    let table = "0::/system.slice/markhor.service\n";

    assert_eq!(
        base_from_table(table, Path::new("/sys/fs/cgroup")),
        Some(PathBuf::from("/sys/fs/cgroup/system.slice/markhor.service"))
    );
    assert_eq!(base_from_table("4:cpu:/x\n", Path::new("/c")), None);
}

#[test]
fn a_lease_is_created_once_and_named_by_its_run() {
    let base = tempfile::tempdir().unwrap();

    std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

    let first = RunCgroup::create_in(base.path(), "r1").unwrap();
    let again = RunCgroup::create_in(base.path(), "r1").unwrap();

    assert_eq!(first, again);
    assert_eq!(first, RunCgroup::named(base.path(), "r1"));
    assert!(base.path().join("markhor-run-local-r1").is_dir());
}

#[test]
fn no_lease_without_a_delegated_base() {
    let base = tempfile::tempdir().unwrap();

    assert_eq!(RunCgroup::create_in(base.path(), "r1"), None);
}

#[test]
fn kill_writes_one_and_populated_reads_the_events_file() {
    let base = tempfile::tempdir().unwrap();

    std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

    let lease = RunCgroup::create_in(base.path(), "r2").unwrap();
    let dir = base.path().join("markhor-run-local-r2");

    assert!(!lease.populated().unwrap());

    std::fs::write(dir.join("cgroup.events"), "populated 1\nfrozen 0\n").unwrap();
    assert!(lease.populated().unwrap());

    lease.kill().unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("cgroup.kill")).unwrap(),
        "1"
    );
}

#[test]
fn the_joiner_writes_zero_into_the_leases_procs_file() {
    let base = tempfile::tempdir().unwrap();

    std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

    let lease = RunCgroup::create_in(base.path(), "r3").unwrap();
    let procs = base.path().join("markhor-run-local-r3/cgroup.procs");

    std::fs::write(&procs, "").unwrap();

    (lease.joiner().unwrap())().unwrap();
    assert_eq!(std::fs::read_to_string(procs).unwrap(), "0");
}

#[test]
fn the_sweep_kills_populated_leases_and_ignores_other_entries() {
    let base = tempfile::tempdir().unwrap();
    let busy = base.path().join("markhor-run-local-busy");
    let other = base.path().join("system.slice");

    std::fs::create_dir(&busy).unwrap();
    std::fs::create_dir(&other).unwrap();
    std::fs::write(busy.join("cgroup.events"), "populated 1\n").unwrap();

    assert_eq!(sweep_leases(base.path()).unwrap(), 1);
    assert_eq!(
        std::fs::read_to_string(busy.join("cgroup.kill")).unwrap(),
        "1"
    );
    assert!(other.is_dir());
}

#[test]
fn the_sweep_leaves_another_servers_leases_alone() {
    let base = tempfile::tempdir().unwrap();
    let mine = RunCgroup::named(base.path(), "r1");
    let theirs = base.path().join("markhor-run-0123456789abcdef-r2");

    std::fs::create_dir(&mine.dir).unwrap();
    std::fs::create_dir(&theirs).unwrap();
    std::fs::write(mine.dir.join("cgroup.events"), "populated 1\n").unwrap();
    std::fs::write(theirs.join("cgroup.events"), "populated 1\n").unwrap();

    assert_eq!(sweep_leases(base.path()).unwrap(), 1);
    assert!(mine.dir.join("cgroup.kill").exists());
    assert!(!theirs.join("cgroup.kill").exists());
}

#[test]
fn a_namespace_is_stable_per_data_folder_and_differs_between_them() {
    let one = namespace_of(Path::new("/data/one"));

    assert_eq!(one, namespace_of(Path::new("/data/one")));
    assert_ne!(one, namespace_of(Path::new("/data/two")));
    assert_eq!(one.len(), 16);
}
