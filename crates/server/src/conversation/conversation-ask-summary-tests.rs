use super::*;

#[test]
fn a_command_shows_only_its_program() {
    let raw = "API_KEY=hunter2 /usr/bin/curl -H 'Authorization: Bearer abc' https://u:p@h/x";
    let shown = safe_approval_summary("Bash", raw);

    assert_eq!(shown, "Bash: curl");
}

#[test]
fn a_file_change_shows_the_path_not_the_content() {
    let raw = "src/app.rs\nlet password = \"hunter2\";\nAWS_SECRET=zzz";
    let shown = safe_approval_summary("Edit", raw);

    assert_eq!(shown, "Edit: src/app.rs");
}

#[test]
fn a_path_with_credentials_is_redacted() {
    let shown = safe_approval_summary("Write", "https://me:hunter2@host/file\nbody");

    assert!(!shown.contains("hunter2"), "{shown}");
}

#[test]
fn raw_input_json_is_never_echoed() {
    for tool in ["Edit", "Bash", "WebFetch", "mcp__db__query"] {
        let shown = safe_approval_summary(tool, r#"{"query":"select password from users"}"#);

        assert!(!shown.contains("select"), "{tool}: {shown}");
        assert!(!shown.contains("password"), "{tool}: {shown}");
    }
}

#[test]
fn an_unknown_tool_is_named_only() {
    assert_eq!(
        safe_approval_summary("WebFetch", "https://host/?token=abc"),
        "Wants to use WebFetch"
    );
}
