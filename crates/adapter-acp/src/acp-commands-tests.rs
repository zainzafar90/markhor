use super::*;

#[test]
fn commands_lose_their_slash_and_blank_descriptions_become_none() {
    let list = json!([
        { "name": "/web", "description": "Search the web" },
        { "name": "plan", "description": "  " },
        { "name": "/" },
        { "description": "no name" },
    ]);
    let commands = parse_commands(Some(&list));

    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].name, "web");
    assert_eq!(commands[0].description.as_deref(), Some("Search the web"));
    assert_eq!(commands[1].description, None);
}

#[test]
fn a_missing_list_is_empty_here_and_unknown_to_the_caller() {
    assert!(parse_commands(None).is_empty());
}

#[test]
fn only_the_commands_update_of_a_session_update_counts() {
    let mut found = None;

    from_notice(
        "session/update",
        &json!({ "update": { "sessionUpdate": "plan" } }),
        &mut found,
    );
    assert!(found.is_none());

    from_notice(
        "session/update",
        &json!({ "update": { "sessionUpdate": "available_commands_update",
                             "availableCommands": [{ "name": "x" }] } }),
        &mut found,
    );
    assert_eq!(found.map(|commands| commands.len()), Some(1));
}
