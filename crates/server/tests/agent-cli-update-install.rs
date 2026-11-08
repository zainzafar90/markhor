#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::harness::Harness;

use support::agent_cli::{Fakes, fake, finished_update, list, server, view, write_script};
use support::agent_update::{codex_body, start, world};

#[tokio::test]
async fn a_standalone_install_updates_in_the_home_that_owns_it() {
    let world = world(
        |_| "echo \"home=$CODEX_HOME\"".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    assert_eq!(start(&client).await.status, 202);

    let done = finished_update(&client, "codex").await;

    let home = world
        .fakes
        .dir
        .ancestors()
        .nth(3)
        .unwrap()
        .canonicalize()
        .unwrap();

    assert!(
        done.output.contains(&format!("home={}", home.display())),
        "{}",
        done.output
    );
}

#[tokio::test]
async fn an_install_no_updater_can_be_proven_to_own_is_not_updated() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let version_file = root.path().join("codex.version");

    std::fs::write(&version_file, "0.150.0\n").unwrap();
    fakes.install("codex", &codex_body(&version_file, "echo ran"));

    let server = server(
        root.path(),
        &[fake(Harness::Codex)],
        fakes.config(Vec::new()),
    );
    let client = server.client();
    let reply = start(&client).await;

    assert!(reply.status >= 400 && reply.status < 500, "{}", reply.body);
    assert!(
        reply.body.contains("Update it the way you installed it"),
        "{}",
        reply.body
    );
    assert_eq!(fakes.count("update"), 0);

    let agents = list(&client, false).await;

    assert_eq!(
        view(&agents, Harness::Codex).update_command,
        "npm install -g @openai/codex"
    );
}

#[tokio::test]
async fn an_npm_install_is_updated_through_npm_never_codex_update() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let version_file = root.path().join("codex.version");
    let package = root.path().join("lib/node_modules/@openai/codex/bin");

    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(&version_file, "0.150.0\n").unwrap();

    let real = write_script(&package, "codex", &codex_body(&version_file, "echo ran"));

    std::os::unix::fs::symlink(&real, fakes.dir.join("codex")).unwrap();
    fakes.install("npm", "echo npm-ran");

    let server = server(
        root.path(),
        &[fake(Harness::Codex)],
        fakes.config(Vec::new()),
    );
    let client = server.client();

    assert_eq!(start(&client).await.status, 202);

    let done = finished_update(&client, "codex").await;
    let prefix = root.path().canonicalize().unwrap();
    let wanted = format!(
        "install -g --prefix {} --allow-scripts=@openai/codex @openai/codex@latest",
        prefix.display()
    );

    assert!(done.output.contains("npm-ran"), "{}", done.output);
    assert_eq!(fakes.count(&wanted), 1, "{:?}", fakes.calls());
    assert_eq!(fakes.count("update"), 0);
}
