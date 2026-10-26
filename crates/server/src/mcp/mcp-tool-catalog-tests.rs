use super::*;

const EXPECTED: [&str; 10] = [
    "whoami",
    "list_agents",
    "list_chats",
    "read_chat",
    "create_chat",
    "send_message",
    "wait_for_turn",
    "stop_chat",
    "schedule_task",
    "list_scheduled_tasks",
];

#[test]
fn the_catalog_is_exactly_the_ten_tools_of_the_spec() {
    let names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();

    assert_eq!(names, EXPECTED);
}

#[test]
fn no_tool_can_approve_answer_archive_delete_push_merge_or_drive_a_terminal() {
    let banned = [
        "approve",
        "answer",
        "respond",
        "decide",
        "archive",
        "delete",
        "push",
        "merge",
        "terminal",
        "preview",
        "mode",
        "permission",
        "pair",
        "device",
        "token",
    ];

    for tool in &TOOLS {
        for word in banned {
            assert!(!tool.name.contains(word), "{} contains {word}", tool.name);
        }
    }
}

#[test]
fn the_pre_allowed_tools_are_only_the_ones_that_read() {
    let mut allowed = read_only_names();

    allowed.sort();

    assert_eq!(
        allowed,
        [
            "list_agents",
            "list_chats",
            "list_scheduled_tasks",
            "read_chat",
            "wait_for_turn",
            "whoami"
        ]
    );
}

#[test]
fn every_tool_is_annotated_and_takes_an_object_without_extra_keys() {
    let listed = tools_list();
    let tools = listed["tools"].as_array().unwrap_or(&Vec::new()).clone();

    assert_eq!(tools.len(), EXPECTED.len());

    for tool in tools {
        let name = tool["name"].as_str().unwrap_or("?");

        assert!(tool["annotations"]["readOnlyHint"].is_boolean(), "{name}");
        assert_eq!(
            tool["annotations"]["destructiveHint"],
            json!(false),
            "{name}"
        );
        assert_eq!(tool["inputSchema"]["type"], json!("object"), "{name}");
        assert_eq!(
            tool["inputSchema"]["additionalProperties"],
            json!(false),
            "{name}"
        );
    }
}

#[test]
fn an_unknown_tool_name_is_not_found() {
    assert!(find_tool("approve_tool").is_none());
    assert!(find_tool("create_chat").is_some());
}
