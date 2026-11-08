use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_contract::harness::Harness;

use super::{Located, locate};
use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::spec::spec_of;

fn install(dir: &Path, name: &str, mode: u32) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();

    let path = dir.join(name);

    std::fs::write(&path, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();

    path
}

fn config(path: &[&Path], usual: &[&Path]) -> AgentCliConfig {
    AgentCliConfig {
        path: Some(std::env::join_paths(path).unwrap()),
        overrides: HashMap::new(),
        usual_dirs: usual.iter().map(|dir| dir.to_path_buf()).collect(),
        probe_limit: Duration::from_secs(1),
        update_limit: Duration::from_secs(1),
        registry: None,
    }
}

#[test]
fn a_binary_on_the_servers_path_is_the_one_the_adapter_runs() {
    let dir = tempfile::tempdir().unwrap();
    let claude = install(dir.path(), "claude", 0o755);
    let spec = spec_of(Harness::Claude).unwrap();

    assert_eq!(
        locate(spec, &config(&[dir.path()], &[])),
        Located::OnPath(claude)
    );
}

#[test]
fn a_binary_only_in_a_usual_folder_is_reported_but_not_adopted() {
    let path_dir = tempfile::tempdir().unwrap();
    let usual = tempfile::tempdir().unwrap();
    let found = install(usual.path(), "codex", 0o755);
    let spec = spec_of(Harness::Codex).unwrap();

    assert_eq!(
        locate(spec, &config(&[path_dir.path()], &[usual.path()])),
        Located::OffPath(found)
    );
}

#[test]
fn a_file_without_the_execute_bit_is_not_installed() {
    let dir = tempfile::tempdir().unwrap();

    install(dir.path(), "pi", 0o644);

    let spec = spec_of(Harness::Pi).unwrap();

    assert_eq!(
        locate(spec, &config(&[dir.path()], &[dir.path()])),
        Located::Missing
    );
}

#[test]
fn an_override_wins_over_path_and_is_never_replaced_by_a_usual_folder() {
    let dir = tempfile::tempdir().unwrap();
    let usual = tempfile::tempdir().unwrap();

    install(dir.path(), "opencode", 0o755);
    install(usual.path(), "opencode", 0o755);

    let spec = spec_of(Harness::Opencode).unwrap();
    let mut wrong = config(&[dir.path()], &[usual.path()]);

    wrong
        .overrides
        .insert(Harness::Opencode, dir.path().join("nope/opencode"));

    assert_eq!(locate(spec, &wrong), Located::Missing);

    let right_path = install(dir.path(), "mine", 0o755);

    wrong
        .overrides
        .insert(Harness::Opencode, right_path.clone());

    assert_eq!(locate(spec, &wrong), Located::OnPath(right_path));
}

#[test]
fn cursor_is_found_as_cursor_agent_first_and_as_agent_when_that_is_all_there_is() {
    let dir = tempfile::tempdir().unwrap();
    let spec = spec_of(Harness::Cursor).unwrap();

    assert_eq!(locate(spec, &config(&[dir.path()], &[])), Located::Missing);

    let short = install(dir.path(), "agent", 0o755);

    assert_eq!(
        locate(spec, &config(&[dir.path()], &[])),
        Located::OnPath(short)
    );

    let long = install(dir.path(), "cursor-agent", 0o755);

    assert_eq!(
        locate(spec, &config(&[dir.path()], &[])),
        Located::OnPath(long)
    );
}

#[test]
fn only_cursor_has_a_second_install_name() {
    let others = [
        Harness::Claude,
        Harness::Codex,
        Harness::Opencode,
        Harness::Pi,
    ];

    assert!(
        others
            .iter()
            .all(|h| spec_of(*h).unwrap().alt_binary.is_none())
    );
}
