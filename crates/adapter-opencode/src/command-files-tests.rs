use std::fs;
use std::path::Path;

use markhor_contract::agent_commands::{AgentCommand, compact_command};

use super::read_commands;
use crate::command_files_read::MAX_FILE_BYTES;

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);

    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn names(commands: &[AgentCommand]) -> Vec<&str> {
    commands
        .iter()
        .map(|command| command.name.as_str())
        .collect()
}

#[test]
fn project_and_global_files_list_after_compact_with_the_project_winning() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let nested = project.path().join("apps/web");

    write(
        home.path(),
        "command/hello.md",
        "---\ndescription: from home\n---\nHi",
    );
    write(home.path(), "commands/mine.md", "no frontmatter");
    write(
        project.path(),
        ".opencode/command/hello.md",
        "---\ndescription: \"from project\"\n---\nHi",
    );
    write(
        project.path(),
        ".opencode/command/git/commit.md",
        "---\ndescription: Commit it\n---\nx",
    );
    fs::create_dir_all(&nested).unwrap();

    let commands = read_commands(Some(home.path()), &nested);

    assert_eq!(commands[0], compact_command());
    assert_eq!(names(&commands), ["compact", "git/commit", "hello", "mine"]);
    assert_eq!(commands[1].description.as_deref(), Some("Commit it"));
    assert_eq!(commands[2].description.as_deref(), Some("from project"));
    assert_eq!(commands[3].description, None);
}

#[test]
fn opencode_json_command_entries_list_and_a_file_wins_over_them() {
    let project = tempfile::tempdir().unwrap();

    write(
        project.path(),
        "opencode.json",
        r#"{ "command": { "test": { "template": "run", "description": "Run tests" }, "ship": { "template": "x" } } }"#,
    );
    write(
        project.path(),
        ".opencode/command/ship.md",
        "---\ndescription: Ship\n---\nx",
    );
    write(project.path(), "opencode.jsonc", "{ // comment\n}");

    let commands = read_commands(None, project.path());

    assert_eq!(names(&commands), ["compact", "ship", "test"]);
    assert_eq!(commands[1].description.as_deref(), Some("Ship"));
    assert_eq!(commands[2].description.as_deref(), Some("Run tests"));
}

#[test]
fn compact_is_never_listed_twice_and_oversized_files_lose_their_text() {
    let project = tempfile::tempdir().unwrap();
    let huge = "a".repeat(MAX_FILE_BYTES as usize + 10);

    write(project.path(), ".opencode/command/compact.md", "x");
    write(
        project.path(),
        ".opencode/command/big.md",
        &format!("---\ndescription: {huge}\n---\n"),
    );

    let commands = read_commands(None, project.path());

    assert_eq!(names(&commands), ["compact", "big"]);
    assert_eq!(commands[1].description, None);
}

#[cfg(unix)]
#[test]
fn a_fifo_named_like_a_command_does_not_block_discovery() {
    let project = tempfile::tempdir().unwrap();
    let fifo = project.path().join(".opencode/command/hang.md");

    fs::create_dir_all(fifo.parent().unwrap()).unwrap();

    let path = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();

    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);

    let root = project.path().to_path_buf();
    let (done, wait) = std::sync::mpsc::channel();

    std::thread::spawn(move || done.send(read_commands(None, &root)));

    let commands = wait
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("discovery hung on a fifo");

    assert_eq!(names(&commands), ["compact", "hang"]);
    assert_eq!(commands[1].description, None);
}

#[test]
fn one_entry_budget_bounds_the_whole_walk() {
    let project = tempfile::tempdir().unwrap();

    for index in 0..3000 {
        write(
            project.path(),
            &format!(".opencode/command/a{index:05}.md"),
            "x",
        );
    }

    assert!(read_commands(None, project.path()).len() <= 1001);
}

#[cfg(unix)]
#[test]
fn directory_symlinks_are_not_followed() {
    let project = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let root = project.path().join(".opencode/command");

    write(outside.path(), "secret.md", "x");
    fs::create_dir_all(&root).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("linked")).unwrap();

    assert_eq!(names(&read_commands(None, project.path())), ["compact"]);
}

#[cfg(unix)]
#[test]
fn a_symlinked_command_root_is_not_followed() {
    let project = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();

    write(outside.path(), "secret.md", "x");
    fs::create_dir_all(project.path().join(".opencode")).unwrap();
    std::os::unix::fs::symlink(outside.path(), project.path().join(".opencode/command")).unwrap();

    assert_eq!(names(&read_commands(None, project.path())), ["compact"]);
}
