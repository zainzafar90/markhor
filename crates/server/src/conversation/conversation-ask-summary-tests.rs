use super::*;

#[test]
fn each_tool_kind_has_a_fixed_label() {
    for (tool, label) in [
        ("Bash", "Run a command"),
        ("shell", "Run a command"),
        ("execute", "Run a command"),
        ("Edit", "Edit a file"),
        ("MultiEdit", "Edit a file"),
        ("Write", "Write a file"),
        ("Read", "Read a file"),
        ("WebFetch", "Fetch a URL"),
    ] {
        assert_eq!(approval_label(tool), label, "{tool}");
    }
}

#[test]
fn unknown_and_acp_titled_tools_use_the_generic_label() {
    for tool in [
        "mcp__db__query",
        "Run `rm -rf /` with password=hunter2",
        "https://u:pw@host/x",
        "",
    ] {
        assert_eq!(approval_label(tool), "Use a tool", "{tool}");
    }
}
