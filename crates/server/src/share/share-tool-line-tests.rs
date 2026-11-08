use super::*;

fn step(name: &str, input: &str, failed: Option<bool>, output: Option<&str>) -> ToolStep {
    ToolStep {
        name: name.to_owned(),
        input_preview: input.to_owned(),
        is_error: failed,
        output_preview: output.map(str::to_owned),
        exit_code: None,
    }
}

#[test]
fn a_reported_exit_code_beats_the_output_text() {
    let failed = ToolStep {
        exit_code: Some(127),
        ..step(
            "Bash",
            r#"{"command":"nope"}"#,
            Some(true),
            Some("Exit code 1"),
        )
    };
    let quiet = ToolStep {
        exit_code: Some(2),
        ..step("Bash", r#"{"command":"nope"}"#, None, Some("no words"))
    };
    let clean = ToolStep {
        exit_code: Some(0),
        ..step("Bash", r#"{"command":"ok"}"#, Some(false), None)
    };

    assert_eq!(tool_line(&failed, "/work"), "Ran `nope` · exit 127");
    assert_eq!(tool_line(&quiet, "/work"), "Ran `nope` · exit 2");
    assert_eq!(tool_line(&clean, "/work"), "Ran `ok`");
}

fn line(name: &str, input: &str) -> String {
    tool_line(&step(name, input, Some(false), None), "/work/app")
}

#[test]
fn a_failed_command_names_its_exit_code() {
    let failed = step(
        "Bash",
        r#"{"command":"pnpm test"}"#,
        Some(true),
        Some("FAIL src/a.test.ts\nExit code 1"),
    );

    assert_eq!(tool_line(&failed, "/work/app"), "Ran `pnpm test` · exit 1");
}

#[test]
fn a_failed_call_without_an_exit_code_says_failed() {
    let failed = step("Bash", r#"{"command":"make"}"#, Some(true), Some("boom"));

    assert_eq!(tool_line(&failed, "/work/app"), "Ran `make` · failed");
}

#[test]
fn a_path_inside_the_chat_folder_is_shown_relative() {
    assert_eq!(
        line(
            "Edit",
            r#"{"file_path":"/work/app/src/queue.rs","old":"x"}"#
        ),
        "Edited src/queue.rs"
    );
}

#[test]
fn a_path_outside_the_chat_folder_keeps_only_its_file_name() {
    assert_eq!(
        line("Read", r#"{"file_path":"/Users/zain/.ssh/config"}"#),
        "Read config"
    );
}

#[test]
fn a_sibling_folder_with_the_same_prefix_is_outside() {
    assert_eq!(
        line("Read", r#"{"file_path":"/work/app-secrets/key.txt"}"#),
        "Read key.txt"
    );
}

#[test]
fn search_fetch_and_todo_calls_read_as_one_phrase() {
    assert_eq!(
        line("Grep", r#"{"pattern":"flaky"}"#),
        "Searched for `flaky`"
    );
    assert_eq!(
        line("WebFetch", r#"{"url":"https://example.com/a/b?q=1"}"#),
        "Fetched example.com"
    );
    assert_eq!(line("TodoWrite", "{}"), "Updated the to-do list");
}

#[test]
fn an_unknown_tool_is_named_and_a_subagent_shows_its_task() {
    assert_eq!(line("mcp__x__ping", "{}"), "Used mcp__x__ping");
    assert_eq!(
        line("Task", r#"{"description":"audit the queue"}"#),
        "Ran a sub-agent: audit the queue"
    );
}

#[test]
fn a_command_with_backticks_and_newlines_stays_one_line() {
    let text = line("Bash", "{\"command\":\"echo `id`\\nls\"}");

    assert_eq!(text, "Ran `echo 'id' ls`");
    assert!(!text.contains('\n'));
}

#[test]
fn a_long_command_is_cut_to_one_short_line() {
    let long = format!(r#"{{"command":"{}"}}"#, "a".repeat(400));
    let text = line("Bash", &long);

    assert!(text.chars().count() <= MAX_LINE_CHARS);
    assert!(text.ends_with('…'));
}

#[test]
fn a_preview_cut_inside_its_value_still_reads() {
    assert_eq!(
        line("Bash", r#"{"command":"cargo test -p zen"#),
        "Ran `cargo test -p zen`"
    );
}
