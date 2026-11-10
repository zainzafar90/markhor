use super::*;

fn command(name: &str, detail: &str, kind: AgentCommandKind) -> AgentCommand {
    AgentCommand {
        name: name.to_owned(),
        description: Some(detail.to_owned()),
        kind,
    }
}

fn sample() -> Vec<AgentCommand> {
    vec![
        command("review", "Check a change", AgentCommandKind::Command),
        command("compact", "Free context", AgentCommandKind::Command),
        command("deploy-helper", "Ship it", AgentCommandKind::Skill),
    ]
}

#[test]
fn an_empty_query_lists_everything_at_the_start() {
    assert_eq!(slash_suggestions(&sample(), "", true).len(), 3);
}

#[test]
fn only_skills_offer_mid_message() {
    let found = slash_suggestions(&sample(), "", false);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].insert, "/deploy-helper ");
}

#[test]
fn names_beat_descriptions_and_misses_drop() {
    let found = slash_suggestions(&sample(), "co", true);

    assert_eq!(found[0].label, "/compact");
    assert!(slash_suggestions(&sample(), "zzz", true).is_empty());
    assert_eq!(
        slash_suggestions(&sample(), "ship", true)[0].label,
        "/deploy-helper"
    );
}

#[test]
fn a_fuzzy_name_still_matches() {
    assert_eq!(
        slash_suggestions(&sample(), "rvw", true)[0].label,
        "/review"
    );
}
