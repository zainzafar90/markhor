use super::*;

fn fields(model: &str, agent: AgentKind) -> Vec<OptionField> {
    toggles(agent, model, None, None)
        .into_iter()
        .map(|toggle| toggle.field)
        .collect()
}

#[test]
fn fast_mode_shows_from_opus_four_five() {
    for model in [
        "opus",
        "opus[1m]",
        "claude-opus-4-5-20251101",
        "claude-opus-5",
    ] {
        assert_eq!(
            fields(model, AgentKind::Claude),
            vec![OptionField::FastMode],
            "{model}"
        );
    }

    for model in [
        "claude-opus-4-1",
        "claude-opus-4-20250514",
        "claude-sonnet-5-5",
    ] {
        assert!(fields(model, AgentKind::Claude).is_empty(), "{model}");
    }
}

#[test]
fn thinking_shows_for_haiku_four_five_only() {
    assert_eq!(
        fields("claude-haiku-4-5-20251001", AgentKind::Claude),
        vec![OptionField::Thinking]
    );
    assert!(fields("claude-haiku-5-5", AgentKind::Claude).is_empty());
}

#[test]
fn other_agents_show_nothing() {
    assert!(fields("opus", AgentKind::Codex).is_empty());
    assert!(fields("default", AgentKind::Claude).is_empty());
}

#[test]
fn saved_state_shows_with_the_agent_defaults() {
    let fast = toggles(AgentKind::Claude, "opus", None, None);
    let set = toggles(AgentKind::Claude, "opus", Some(true), None);
    let thinking = toggles(AgentKind::Claude, "claude-haiku-4-5", None, None);
    let off = toggles(AgentKind::Claude, "claude-haiku-4-5", None, Some(false));

    assert!(!fast[0].on);
    assert!(set[0].on);
    assert!(thinking[0].on);
    assert!(!off[0].on);
    assert_eq!(set[0].label, "Fast mode");
}
