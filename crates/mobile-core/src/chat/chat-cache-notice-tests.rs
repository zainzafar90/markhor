use super::*;

const LAST: &str = "2026-11-15T01:00:00Z";
const HOUR: i64 = 3_600_000;

fn last_ms() -> i64 {
    unix_millis(LAST).unwrap()
}

fn notice(
    agent: AgentKind,
    last: Option<&str>,
    tokens: Option<u64>,
    idle: i64,
    dismissed: Option<&str>,
) -> Option<String> {
    cache_notice_text(
        agent,
        last.map(str::to_owned),
        tokens,
        last_ms() + idle,
        dismissed.map(str::to_owned),
    )
}

fn claude(tokens: Option<u64>, idle: i64) -> Option<String> {
    notice(AgentKind::Claude, Some(LAST), tokens, idle, None)
}

#[test]
fn an_idle_chat_with_a_big_context_gets_the_line() {
    assert_eq!(
        claude(Some(120_000), 2 * HOUR).as_deref(),
        Some(
            "This chat has been idle for 2 h. The next message may re-read about 120K tokens of context."
        )
    );
}

#[test]
fn a_chat_idle_less_than_the_lifetime_gets_none() {
    assert_eq!(claude(Some(120_000), 4 * 60_000), None);
    assert_eq!(claude(Some(120_000), 70 * 60_000 - 1), None);
    assert!(claude(Some(120_000), 70 * 60_000).is_some());
}

#[test]
fn a_small_context_gets_none_and_the_floor_counts() {
    assert_eq!(claude(Some(NOTICE_MIN_TOKENS - 1), 2 * HOUR), None);
    assert!(claude(Some(NOTICE_MIN_TOKENS), 2 * HOUR).is_some());
}

#[test]
fn an_unknown_context_or_a_chat_that_never_ran_gets_none() {
    assert_eq!(claude(None, 2 * HOUR), None);
    assert_eq!(
        notice(AgentKind::Claude, None, Some(120_000), 2 * HOUR, None),
        None
    );
}

#[test]
fn a_dismissed_notice_stays_away_until_the_next_model_activity() {
    assert_eq!(
        notice(
            AgentKind::Claude,
            Some(LAST),
            Some(120_000),
            2 * HOUR,
            Some(LAST)
        ),
        None
    );
    assert!(
        notice(
            AgentKind::Claude,
            Some(LAST),
            Some(120_000),
            2 * HOUR,
            Some("2026-11-14T00:00:00Z")
        )
        .is_some()
    );
}

#[test]
fn an_agent_without_a_known_lifetime_gets_none() {
    for agent in [
        AgentKind::Codex,
        AgentKind::Opencode,
        AgentKind::Pi,
        AgentKind::Cursor,
        AgentKind::Acp,
        AgentKind::Fake,
    ] {
        assert_eq!(
            notice(agent, Some(LAST), Some(120_000), 2 * HOUR, None),
            None
        );
    }
}

#[test]
fn an_unreadable_time_gets_none() {
    assert_eq!(
        notice(
            AgentKind::Claude,
            Some("yesterday"),
            Some(120_000),
            2 * HOUR,
            None
        ),
        None
    );
}

#[test]
fn idle_times_read_in_minutes_hours_and_days() {
    assert_eq!(idle_label(5 * 60_000), "5 min");
    assert_eq!(idle_label(90 * 60_000), "1 h");
    assert_eq!(idle_label(50 * HOUR), "2 days");
}

#[test]
fn token_counts_read_like_the_web() {
    assert_eq!(format_tokens(999), "999");
    assert_eq!(format_tokens(1_500), "1.5K");
    assert_eq!(format_tokens(2_000), "2K");
    assert_eq!(format_tokens(120_000), "120K");
    assert_eq!(format_tokens(1_500_000), "1.5M");
}

#[test]
fn the_line_never_names_a_price() {
    let text = claude(Some(120_000), 2 * HOUR).unwrap();

    assert!(!text.contains('$') && !text.to_lowercase().contains("cost"));
}
