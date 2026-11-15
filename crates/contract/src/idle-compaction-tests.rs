use super::*;

const HOUR: i64 = 60 * 60_000;

fn facts() -> IdleFacts<'static> {
    IdleFacts {
        mode: IdleCompaction::OnReturn,
        harness: Harness::Claude,
        text: "next",
        skipped: false,
        last_model_at_ms: Some(0),
        context_tokens: Some(250_000),
        now_ms: 2 * HOUR,
    }
}

#[test]
fn an_idle_big_claude_chat_compacts_before_sending() {
    assert_eq!(idle_compaction_tokens(&facts()), Some(250_000));
}

#[test]
fn the_idle_threshold_is_the_cache_lifetime() {
    let just_under = IdleFacts {
        now_ms: CLAUDE_CACHE_LIFETIME_MS - 1,
        ..facts()
    };
    let exactly = IdleFacts {
        now_ms: CLAUDE_CACHE_LIFETIME_MS,
        ..facts()
    };

    assert_eq!(idle_compaction_tokens(&just_under), None);
    assert_eq!(idle_compaction_tokens(&exactly), Some(250_000));
}

#[test]
fn the_size_threshold_is_the_minimum() {
    let small = IdleFacts {
        context_tokens: Some(IDLE_COMPACT_MIN_TOKENS - 1),
        ..facts()
    };
    let enough = IdleFacts {
        context_tokens: Some(IDLE_COMPACT_MIN_TOKENS),
        ..facts()
    };

    assert_eq!(idle_compaction_tokens(&small), None);
    assert_eq!(
        idle_compaction_tokens(&enough),
        Some(IDLE_COMPACT_MIN_TOKENS)
    );
}

#[test]
fn mode_never_sends_as_is() {
    let never = IdleFacts {
        mode: IdleCompaction::Never,
        ..facts()
    };

    assert_eq!(idle_compaction_tokens(&never), None);
}

#[test]
fn other_agents_are_not_compacted() {
    for harness in [Harness::Codex, Harness::Opencode] {
        assert_eq!(
            idle_compaction_tokens(&IdleFacts { harness, ..facts() }),
            None
        );
    }
}

#[test]
fn a_chat_that_never_ran_or_has_no_size_is_left_alone() {
    let never_ran = IdleFacts {
        last_model_at_ms: None,
        ..facts()
    };
    let unknown_size = IdleFacts {
        context_tokens: None,
        ..facts()
    };

    assert_eq!(idle_compaction_tokens(&never_ran), None);
    assert_eq!(idle_compaction_tokens(&unknown_size), None);
}

#[test]
fn a_skipped_send_and_a_compact_command_are_never_compacted_first() {
    let skipped = IdleFacts {
        skipped: true,
        ..facts()
    };
    let compact = IdleFacts {
        text: "/compact",
        ..facts()
    };

    assert_eq!(idle_compaction_tokens(&skipped), None);
    assert_eq!(idle_compaction_tokens(&compact), None);
}

#[test]
fn modes_use_their_wire_names() {
    assert_eq!(
        IdleCompaction::parse("on_return"),
        Some(IdleCompaction::OnReturn)
    );
    assert_eq!(IdleCompaction::parse("never"), Some(IdleCompaction::Never));
    assert_eq!(IdleCompaction::parse("off"), None);
    assert_eq!(IdleCompaction::default(), IdleCompaction::OnReturn);
}
