use markhor_contract::agent_commands::AgentCommandKind;
use serde_json::json;

use super::{SlashCommand, parse_commands, slash_command};

fn command(name: &str, text: &str) -> Option<SlashCommand> {
    Some(SlashCommand {
        name: name.to_owned(),
        text: text.to_owned(),
    })
}

#[test]
fn a_slash_text_splits_into_a_name_and_its_arguments() {
    assert_eq!(slash_command("/hello WORLD"), command("hello", "WORLD"));
    assert_eq!(
        slash_command("  /review  main  branch \n"),
        command("review", "main  branch")
    );
    assert_eq!(slash_command("/init"), command("init", ""));
    assert_eq!(slash_command("/"), None);
    assert_eq!(slash_command("plain /text"), None);
}

#[test]
fn the_recorded_list_keeps_compact_first_and_never_twice() {
    let reply = json!({ "location": { "directory": "/work" }, "data": [
        { "name": "init", "description": "guided AGENTS.md setup" },
        { "name": "compact", "description": "theirs" },
        { "name": "", "description": "no name" },
        { "name": "hello", "description": " " },
    ] });
    let commands = parse_commands(&reply).unwrap();
    let names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();

    assert_eq!(names, ["compact", "init", "hello"]);
    assert_eq!(
        commands[1].description.as_deref(),
        Some("guided AGENTS.md setup")
    );
    assert_eq!(commands[2].description, None);
    assert_eq!(commands[2].kind, AgentCommandKind::Command);
    assert!(parse_commands(&json!({ "data": {} })).is_err());
}
