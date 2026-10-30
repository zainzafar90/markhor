use markhor_contract::usage::{ModelUsage, UsageCompleteness, UsageScope};

use super::*;

fn counts(uncached: u64, read: Option<u64>) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: uncached,
        cache_read_tokens: read,
        cache_write_tokens: Some(10),
        cache_write_5m_tokens: Some(0),
        cache_write_1h_tokens: Some(10),
        output_tokens: 5,
        reported_cost_usd: None,
    }
}

fn usage(run: Option<TokenCounts>, models: Vec<ModelUsage>) -> Option<Usage> {
    Some(Usage {
        scope: UsageScope::Tree,
        completeness: UsageCompleteness::Complete,
        run,
        /* a huge total that must never be summed */
        session: Some(counts(1_000_000, Some(1_000_000))),
        models,
    })
}

fn run(harness: Harness, usage: Option<Usage>) -> RunFacts {
    RunFacts {
        harness,
        started_model: "started".to_owned(),
        usage,
    }
}

#[test]
fn deltas_add_up_and_sessions_never_count() {
    let opus = |run| ModelUsage {
        model: "opus".to_owned(),
        run,
        session: Some(counts(9_999, None)),
    };
    let summary = summarize(vec![
        run(
            Harness::Claude,
            usage(
                Some(counts(100, Some(50))),
                vec![opus(Some(counts(100, Some(50))))],
            ),
        ),
        run(
            Harness::Claude,
            usage(
                Some(counts(20, Some(5))),
                vec![opus(Some(counts(20, Some(5))))],
            ),
        ),
    ]);
    let claude = &summary[0];

    assert_eq!(claude.runs, 2);
    assert_eq!(claude.unknown_runs, 0);
    assert_eq!(claude.counts.unwrap().uncached_input_tokens, 120);
    assert_eq!(claude.counts.unwrap().cache_read_tokens, Some(55));
    assert_eq!(claude.counts.unwrap().cache_write_1h_tokens, Some(20));
    assert_eq!(claude.models[0].model, "opus");
    assert_eq!(claude.models[0].counts, claude.counts);
}

#[test]
fn missing_deltas_count_unknown_and_unknown_fields_stay_null() {
    let summary = summarize(vec![
        run(Harness::Codex, usage(Some(counts(30, None)), Vec::new())),
        run(Harness::Codex, usage(None, Vec::new())),
        run(Harness::Codex, None),
        run(Harness::Claude, None),
    ]);
    let (claude, codex) = (&summary[0], &summary[1]);

    assert_eq!(
        (claude.harness, claude.runs, claude.unknown_runs),
        (Harness::Claude, 1, 1)
    );
    assert_eq!(claude.counts, None);
    assert_eq!((codex.runs, codex.unknown_runs), (3, 2));
    assert_eq!(codex.counts.unwrap().uncached_input_tokens, 30);
    assert_eq!(codex.counts.unwrap().cache_read_tokens, None);
    assert_eq!(codex.models[0].model, "started");
    assert_eq!((codex.models[0].runs, codex.models[0].unknown_runs), (3, 2));
}

#[test]
fn a_model_without_its_own_delta_is_unknown_for_that_model() {
    let models = vec![
        ModelUsage {
            model: "sonnet".to_owned(),
            run: Some(counts(7, Some(1))),
            session: None,
        },
        ModelUsage {
            model: "haiku".to_owned(),
            run: None,
            session: Some(counts(3, Some(1))),
        },
    ];
    let summary = summarize(vec![run(
        Harness::Claude,
        usage(Some(counts(10, Some(2))), models),
    )]);
    let rows: Vec<(&str, u64, u64)> = summary[0]
        .models
        .iter()
        .map(|m| (m.model.as_str(), m.runs, m.unknown_runs))
        .collect();

    assert_eq!(rows, [("haiku", 1, 1), ("sonnet", 1, 0)]);
    assert_eq!(summary[0].unknown_runs, 0);
}

#[test]
fn nothing_ran_means_no_agents() {
    assert!(summarize(Vec::new()).is_empty());
}

#[test]
fn children_unknown_runs_count_as_partial_but_never_as_unknown() {
    let partial = |run: Option<TokenCounts>| {
        usage(run, Vec::new()).map(|usage| Usage {
            completeness: UsageCompleteness::ChildrenUnknown,
            ..usage
        })
    };
    let summary = summarize(vec![
        run(Harness::Claude, partial(Some(counts(10, Some(1))))),
        run(Harness::Claude, partial(None)),
        run(Harness::Claude, usage(Some(counts(5, Some(1))), Vec::new())),
    ]);
    let claude = &summary[0];

    assert_eq!(
        (claude.runs, claude.unknown_runs, claude.partial_runs),
        (3, 1, 1)
    );
    assert_eq!(claude.models[0].partial_runs, 1);
    assert_eq!(claude.counts.unwrap().uncached_input_tokens, 15);
    assert_eq!(
        tally_runs([partial(Some(counts(1, None))), None]),
        RunTally {
            runs: 2,
            unknown_runs: 1,
            partial_runs: 1,
            counts: Some(counts(1, None)),
        }
    );
}
