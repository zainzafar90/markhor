#![allow(clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;

use markhor_contract::agent_mcp::McpToken;

use super::*;

fn attach() -> McpAttach {
    McpAttach {
        url: "http://127.0.0.1:4455/mcp".to_owned(),
        token: McpToken::new("zmcp_secret-token".to_owned()),
        read_only_tools: vec!["whoami".to_owned(), "list_chats".to_owned()],
    }
}

#[test]
fn the_config_file_is_private_and_holds_the_token_and_the_url() {
    let file = McpConfigFile::write(&attach()).unwrap();
    let mode = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;
    let text = std::fs::read_to_string(file.path()).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    let server = &parsed["mcpServers"]["markhor"];

    assert_eq!(mode(&file.path()), 0o600);
    assert_eq!(mode(file.path().parent().unwrap()), 0o700);
    assert_eq!(server["type"], "http");
    assert_eq!(server["url"], "http://127.0.0.1:4455/mcp");
    assert_eq!(
        server["headers"]["Authorization"],
        "Bearer zmcp_secret-token"
    );
}

#[test]
fn the_entry_outlasts_the_longest_wait_tool() {
    let file = McpConfigFile::write(&attach()).unwrap();
    let text = std::fs::read_to_string(file.path()).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();

    assert_eq!(parsed["mcpServers"]["markhor"]["timeout"], 2_100_000);
}

#[test]
fn the_folder_is_removed_when_the_process_group_drops_it() {
    let file = McpConfigFile::write(&attach()).unwrap();
    let folder = file.path().parent().unwrap().to_path_buf();

    assert!(folder.exists());
    drop(file);
    assert!(!folder.exists());
}

#[test]
fn the_command_line_names_the_file_and_never_the_token() {
    let file = McpConfigFile::write(&attach()).unwrap();
    let args = mcp_args(&file.path(), &attach());

    assert_eq!(args[0], "--mcp-config");
    assert_eq!(args[1], file.path().display().to_string());
    assert!(args.iter().all(|arg| !arg.contains("zmcp_secret-token")));
}

#[test]
fn only_read_tools_are_pre_allowed() {
    let args = mcp_args(Path::new("/x/mcp.json"), &attach());

    assert_eq!(args[2], "--allowedTools");
    assert_eq!(args[3], "mcp__markhor__whoami,mcp__markhor__list_chats");
}

#[test]
fn no_read_tools_means_no_allow_list_at_all() {
    let mut bare = attach();

    bare.read_only_tools.clear();

    assert_eq!(mcp_args(Path::new("/x/mcp.json"), &bare).len(), 2);
}

#[test]
fn per_turn_setup_of_the_config_file_has_not_regressed_past_twenty_milliseconds_on_average() {
    let started = std::time::Instant::now();

    for _ in 0..20 {
        drop(McpConfigFile::write(&attach()).unwrap());
    }

    assert!(started.elapsed() / 20 < std::time::Duration::from_millis(20));
}
