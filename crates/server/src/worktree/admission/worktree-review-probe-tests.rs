#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::worktree::move_test_world::{git, world};
use crate::worktree::row::find_worktree;

fn install(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);

    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn old_git_and_existing_pr_probes_use_isolated_tools() {
    let dir = tempfile::tempdir().unwrap();

    install(
        dir.path(),
        "git",
        "#!/bin/sh\nif [ \"$1\" = --version ]; then\n echo version >> \"$MARKHOR_REVIEW_PROBE/versions\"\n echo 'git version 2.40.4'\n exit 0\nfi\ncase \"$*\" in *ahead-behind*) echo unsupported >&2; exit 99;; esac\nexec /usr/bin/git \"$@\"\n",
    );

    install(
        dir.path(),
        "gh",
        "#!/bin/sh\ncase \"$1 $2\" in\n 'auth status') exit 0;;\n 'pr view') echo '{\"number\":7,\"url\":\"https://github.com/test/site/pull/7\",\"state\":\"OPEN\",\"isDraft\":false}'; exit 0;;\nesac\necho unexpected >&2\nexit 99\n",
    );

    for test in ["older_git_probe", "existing_pr_probe"] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("worktree::review_probe_tests::{test}"),
                "--nocapture",
            ])
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(dir.path().to_path_buf())
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .env("MARKHOR_REVIEW_PROBE", dir.path())
            .output()
            .unwrap();

        assert!(
            output.status.success(),
            "{test}: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    assert_eq!(
        std::fs::read_to_string(dir.path().join("versions"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[tokio::test]
async fn older_git_probe() {
    if std::env::var_os("MARKHOR_REVIEW_PROBE").is_none() {
        return;
    }

    let world = world().await;
    let id = world.id;

    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    std::fs::write(world.folder.join("feature"), "done").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "feature"]);

    for _ in 0..2 {
        let counts = crate::worktree::status_batch::unpushed_counts(
            std::slice::from_ref(&record),
            std::sync::Arc::new(tokio::sync::Semaphore::new(8)),
        )
        .await;

        assert_eq!(counts[&id], Some(1));
    }
}

#[tokio::test]
async fn existing_pr_probe() {
    if std::env::var_os("MARKHOR_REVIEW_PROBE").is_none() {
        return;
    }

    use crate::adapter_select::Adapters;
    use markhor_adapter_fake::{Barriers, FakeAdapter};
    use markhor_contract::harness::Harness;

    let world = world().await;
    let id = world.id;

    git(
        &world.project,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/test/site.git",
        ],
    );

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "UPDATE worktrees SET base_branch = 'unavailable' WHERE worktree_id = ?1",
                [id.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let adapters = std::sync::Arc::new(
        Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap(),
    );

    let warm =
        crate::warm::chats::WarmChats::load(world.ctx.store.clone(), adapters, Default::default())
            .await
            .unwrap();

    let ctx = crate::git::chat::GitCtx {
        store: &world.ctx.store,
        locks: &world.ctx.folders,
        warm: &warm,
    };

    let result = crate::git::pr::pr_action(
        ctx,
        world.chat,
        markhor_contract::git_action::GitPrBody {
            title: None,
            body: None,
        },
    )
    .await
    .unwrap();

    let recorded = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    assert!(!result.done);
    assert_eq!(recorded.pr_number, Some(7));

    assert_eq!(
        recorded.pr_url.as_deref(),
        Some("https://github.com/test/site/pull/7")
    );
}
