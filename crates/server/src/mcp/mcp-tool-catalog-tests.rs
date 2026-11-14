use super::*;

const EXPECTED: [&str; 12] = [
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
    "show_file",
    "next_step",
];

#[test]
fn the_catalog_is_exactly_the_twelve_tools_of_the_spec() {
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
            "next_step",
            "read_chat",
            "show_file",
            "wait_for_turn",
            "whoami"
        ]
    );
}

#[test]
fn every_tool_is_annotated_and_takes_an_object_without_extra_keys() {
    let listed = tools_list(ProjectTools::BOTH);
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

fn listed_names(on: ProjectTools) -> Vec<String> {
    tools_list(on)["tools"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|tool| tool["name"].as_str().unwrap_or("?").to_owned())
        .collect()
}

#[test]
fn each_switch_lists_only_its_own_tools() {
    let show = ["show_file", "next_step"];

    assert!(listed_names(ProjectTools::NONE).is_empty());
    assert_eq!(listed_names(ProjectTools::SHOW), show);
    assert_eq!(listed_names(ProjectTools::CHAT).len(), 10);
    assert!(
        !listed_names(ProjectTools::CHAT)
            .iter()
            .any(|name| show.contains(&name.as_str()))
    );
    assert_eq!(listed_names(ProjectTools::BOTH).len(), 12);
}

#[test]
fn the_two_show_tools_never_ask_for_approval() {
    for name in ["show_file", "next_step"] {
        let tool = find_tool(name).unwrap();

        assert!(tool.read_only, "{name}");
        assert_eq!(tool.group, ToolGroup::Show, "{name}");
    }
}

#[test]
fn the_two_show_tools_stay_under_1400_characters_with_their_schemas() {
    let size: usize = ["show_file", "next_step"]
        .iter()
        .map(|name| {
            let tool = find_tool(name).unwrap();

            tool.name.len() + tool.description.len() + (tool.schema)().to_string().len()
        })
        .sum();

    assert!(size < 1400, "{size} characters");
}

#[test]
fn next_step_tells_the_agent_to_call_it_once_as_the_last_thing() {
    let text = find_tool("next_step").unwrap().description;

    assert!(text.contains("once"));
    assert!(text.contains("last thing before your final message"));
}

#[test]
fn show_file_says_a_self_contained_page_plays_in_the_chat() {
    let text = find_tool("show_file").unwrap().description;

    assert!(text.contains("self-contained .html page"));
    assert!(text.contains("plays in the chat"));
    assert!(text.contains("inline CSS and JS"));
}
