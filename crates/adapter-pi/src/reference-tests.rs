use std::path::{Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::project::ReferenceDir;

use crate::reference::ReferenceGuard;

fn reference(path: &Path) -> ReferenceDir {
    ReferenceDir {
        path: path.display().to_string(),
        hint: None,
    }
}

struct Layout {
    _root: tempfile::TempDir,
    work: PathBuf,
    guard: ReferenceGuard,
}

fn layout() -> Layout {
    let root = tempfile::TempDir::new().unwrap();
    let work = root.path().join("work");
    let refs = root.path().join("refs");

    std::fs::create_dir_all(work.join("sub")).unwrap();
    std::fs::create_dir_all(refs.join("cards")).unwrap();
    std::os::unix::fs::symlink(&refs, work.join("link")).unwrap();
    std::fs::write(refs.join("cards/a.tsx"), "x").unwrap();
    std::os::unix::fs::symlink(refs.join("cards/a.tsx"), work.join("alias.tsx")).unwrap();

    let guard = ReferenceGuard::new(&work.display().to_string(), &[reference(&refs)]).unwrap();

    Layout {
        _root: root,
        work,
        guard,
    }
}

#[test]
fn tricks_resolve_back_into_the_reference() {
    let layout = layout();
    let refs = layout.work.join("../refs");

    let tricks = [
        format!("{}/cards/a.tsx", refs.display()),
        format!("{}/cards/", refs.display()),
        format!("{}/sub/../../refs/new.ts", layout.work.display()),
        "../refs/cards/new-dir/b.ts".to_owned(),
        "link/cards/a.tsx".to_owned(),
        "link/missing/../x.ts".to_owned(),
        "alias.tsx".to_owned(),
        "./sub/../link/".to_owned(),
    ];

    for trick in tricks {
        assert!(
            layout.guard.guarded_root(&trick).unwrap().is_some(),
            "{trick}"
        );
    }
}

#[test]
fn dot_dot_is_lexical_before_symlinks_like_pi() {
    let root = tempfile::TempDir::new().unwrap();
    let work = root.path().join("work");
    let elsewhere = root.path().join("elsewhere/deep");

    std::fs::create_dir_all(work.join("refs")).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, work.join("away")).unwrap();

    let guard = ReferenceGuard::new(
        &work.display().to_string(),
        &[reference(&work.join("refs"))],
    )
    .unwrap();

    assert!(guard.guarded_root("away/../refs/a.ts").unwrap().is_some());
    assert!(guard.guarded_root("away/../a.ts").unwrap().is_none());
}

#[test]
fn project_files_and_lookalikes_stay_writable() {
    let layout = layout();
    let lookalike = layout.work.join("../refs-other/x.ts");

    assert!(layout.guard.guarded_root("sub/x.ts").unwrap().is_none());
    assert!(
        layout
            .guard
            .guarded_root("link/../sub/x.ts")
            .unwrap()
            .is_none()
    );
    assert!(
        layout
            .guard
            .guarded_root(&lookalike.display().to_string())
            .unwrap()
            .is_none()
    );
}

#[test]
fn bad_reference_folders_are_rejected() {
    let layout = layout();
    let file = layout.work.join("alias.tsx");
    let missing = layout.work.join("nope");
    let cwd = layout.work.display().to_string();

    for bad in [file, missing, PathBuf::from("relative/dir")] {
        let result = ReferenceGuard::new(&cwd, &[reference(&bad)]);

        assert!(matches!(result, Err(AdapterError::InvalidRequest(_))));
    }

    assert!(ReferenceGuard::new(&cwd, &[]).unwrap().roots().is_empty());
}

#[test]
fn dangling_symlinks_into_a_reference_are_followed_and_loops_fail_closed() {
    let layout = layout();
    let link = |target: &str, name: &str| {
        std::os::unix::fs::symlink(target, layout.work.join(name)).unwrap();
    };
    let refs = layout.work.join("../refs");

    link(
        &refs.join("cards/new.ts").display().to_string(),
        "dangling.ts",
    );
    link("../refs/new-dir/b.ts", "relative.ts");
    link("hop.ts", "chain.ts");
    link("dangling.ts", "hop.ts");
    link("loop-b", "loop-a");
    link("loop-a", "loop-b");
    link("nowhere/x.ts", "outside.ts");

    for inside in ["dangling.ts", "relative.ts", "chain.ts"] {
        assert!(
            layout.guard.guarded_root(inside).unwrap().is_some(),
            "{inside}"
        );
    }

    assert!(layout.guard.guarded_root("outside.ts").unwrap().is_none());
    assert!(layout.guard.guarded_root("loop-a").is_err());
}
