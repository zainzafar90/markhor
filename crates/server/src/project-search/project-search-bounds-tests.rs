use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use super::*;

fn limits(cap: u64, max_skipped: usize) -> SizeLimits {
    SizeLimits {
        cap,
        max_skipped,
        time: Duration::from_secs(10),
    }
}

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();

    assert!(done.success(), "git {args:?}");
}

fn write(root: &Path, name: &str, bytes: usize) {
    let path = root.join(name);

    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, vec![b'x'; bytes]).unwrap();
}

async fn bounded(
    root: &Path,
    mode: Mode,
    within: Option<&str>,
    limits: SizeLimits,
) -> Result<Bounded, OpError> {
    oversized(root, mode, within.map(Path::new), limits, Arc::new(())).await
}

fn skipped(bounded: Result<Bounded, OpError>) -> Vec<String> {
    match bounded.ok().unwrap() {
        Bounded::Skip(paths) => paths,
        _ => panic!("expected a skip list"),
    }
}

#[tokio::test]
async fn only_large_files_in_scope_count_toward_the_limit() {
    for mode in [Mode::Repo, Mode::NoIndex] {
        let dir = crate::files::real_tempdir::real_tempdir();

        for index in 0..5 {
            write(dir.path(), &format!("other/big{index}.bin"), 20);
        }

        write(dir.path(), "src/big.bin", 20);
        write(dir.path(), "src/small.txt", 3);

        if mode == Mode::Repo {
            git(dir.path(), &["init", "-q"]);
        }

        let scoped = bounded(dir.path(), mode, Some("src"), limits(10, 3)).await;
        let whole = bounded(dir.path(), mode, None, limits(10, 3)).await;

        assert_eq!(skipped(scoped), ["src/big.bin"], "{mode:?}");
        assert!(whole.is_err(), "{mode:?}: six large files exceed three");
    }
}

/* macOS refuses that name; listing is faked */
#[test]
fn a_file_with_a_name_git_cannot_be_told_to_skip_is_refused_when_it_cannot_be_trusted() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let listed = vec![b"bad\xff.txt".to_vec()];
    let flag = AtomicBool::new(false);

    assert!(matches!(
        scan(dir.path(), Some(listed), None, limits(10, 3), &flag),
        Err(Stop::Unnameable)
    ));
}

#[tokio::test]
async fn a_file_whose_size_cannot_be_read_is_left_out_not_trusted() {
    let dir = crate::files::real_tempdir::real_tempdir();

    write(dir.path(), "locked/f.txt", 3);
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "-A"]);
    std::fs::set_permissions(
        dir.path().join("locked"),
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();

    let found = skipped(bounded(dir.path(), Mode::Repo, None, limits(10, 3)).await);

    std::fs::set_permissions(
        dir.path().join("locked"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();

    assert_eq!(found, ["locked/f.txt"]);
}

#[test]
fn a_cancelled_scan_stops_at_once() {
    let dir = crate::files::real_tempdir::real_tempdir();

    write(dir.path(), "a.txt", 3);

    let cancelled = AtomicBool::new(true);

    assert!(matches!(
        scan(dir.path(), None, None, limits(10, 3), &cancelled),
        Err(Stop::Cancelled)
    ));
}

#[tokio::test]
async fn the_admission_slot_is_released_once_the_scan_has_stopped() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let hold = Arc::new(());

    write(dir.path(), "a.txt", 3);
    bounded_with(dir.path(), hold.clone()).await;

    for _ in 0..100 {
        if Arc::strong_count(&hold) == 1 {
            return;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    panic!("the blocking scan kept the slot");
}

async fn bounded_with(root: &Path, hold: Arc<()>) {
    let _ = oversized(root, Mode::NoIndex, None, limits(10, 3), hold).await;
}
