use super::*;

/* the web's idle-compaction-decision tests, same inputs and words */
const HOUR: i64 = 3_600_000;
const BIG: IdleNotice = IdleNotice {
    idle_ms: 2 * HOUR,
    tokens: 250_000,
};

#[test]
fn mode_on_claude_and_a_big_context_compact_first() {
    assert!(compacts_before_sending(
        Some(IdleMode::OnReturn),
        AgentKind::Claude,
        BIG
    ));
}

#[test]
fn mode_never_or_not_yet_loaded_keeps_the_old_notice() {
    assert!(!compacts_before_sending(
        Some(IdleMode::Never),
        AgentKind::Claude,
        BIG
    ));
    assert!(!compacts_before_sending(None, AgentKind::Claude, BIG));
}

#[test]
fn other_agents_are_not_compacted_first() {
    assert!(!compacts_before_sending(
        Some(IdleMode::OnReturn),
        AgentKind::Codex,
        BIG
    ));
}

#[test]
fn the_size_floor_is_the_servers_and_inclusive() {
    let at = |tokens| IdleNotice { tokens, ..BIG };

    assert!(!compacts_before_sending(
        Some(IdleMode::OnReturn),
        AgentKind::Claude,
        at(IDLE_COMPACT_MIN_TOKENS - 1)
    ));
    assert!(compacts_before_sending(
        Some(IdleMode::OnReturn),
        AgentKind::Claude,
        at(IDLE_COMPACT_MIN_TOKENS)
    ));
}

#[test]
fn the_line_says_how_long_and_how_much() {
    let notice = IdleNotice {
        idle_ms: 2 * HOUR,
        tokens: 120_000,
    };

    assert_eq!(
        will_compact_text(notice),
        "Idle 2 h \u{b7} will compact about 120K tokens before sending"
    );
}

fn view(tokens: u64, mode: Option<IdleMode>) -> Option<CacheNoticeView> {
    let last = "2026-11-15T01:00:00Z";
    let at = markhor_contract::unix_time::unix_millis(last).unwrap() + 2 * HOUR;

    cache_notice(
        AgentKind::Claude,
        Some(last.to_owned()),
        Some(tokens),
        at,
        None,
        mode,
    )
}

#[test]
fn a_big_idle_claude_chat_with_the_mode_on_shows_the_will_compact_line() {
    let shown = view(250_000, Some(IdleMode::OnReturn)).unwrap();

    assert!(shown.compacts_first);
    assert_eq!(
        shown.text,
        "Idle 2 h \u{b7} will compact about 250K tokens before sending"
    );
}

#[test]
fn between_the_two_floors_the_old_notice_stays_even_with_the_mode_on() {
    let shown = view(120_000, Some(IdleMode::OnReturn)).unwrap();

    assert!(!shown.compacts_first);
    assert!(shown.text.starts_with("This chat has been idle for 2 h."));
}

#[test]
fn with_the_mode_off_or_unknown_the_old_notice_shows() {
    for mode in [Some(IdleMode::Never), None] {
        assert!(!view(250_000, mode).unwrap().compacts_first);
    }
}

#[test]
fn a_small_context_shows_nothing_in_any_mode() {
    assert_eq!(view(10_000, Some(IdleMode::OnReturn)), None);
}

#[test]
fn the_line_reads_as_the_shared_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!(
        "../../../contract/fixtures/vectors/compaction-text.json"
    ))
    .unwrap();

    assert_eq!(
        markhor_contract::idle_compaction::CLAUDE_CACHE_LIFETIME_MS,
        vectors["cache_lifetime_ms"].as_i64().unwrap()
    );

    for row in vectors["notices"].as_array().unwrap() {
        let mode = row["mode"].as_str().map(|name| {
            if name == "on_return" {
                IdleMode::OnReturn
            } else {
                IdleMode::Never
            }
        });
        let last = "2026-11-15T01:00:00Z";
        let at = markhor_contract::unix_time::unix_millis(last).unwrap()
            + row["idle_ms"].as_i64().unwrap();
        let shown = cache_notice(
            AgentKind::Claude,
            Some(last.to_owned()),
            row["tokens"].as_u64(),
            at,
            None,
            mode,
        )
        .unwrap();

        assert_eq!(shown.text, row["text"].as_str().unwrap());
    }
}
