use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness, UsageScope};

use super::with_runs;

fn counts(input: u64) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: input,
        output_tokens: input / 10,
        ..TokenCounts::default()
    }
}

fn snapshot(input: u64) -> Usage {
    Usage {
        scope: UsageScope::Tree,
        completeness: UsageCompleteness::Complete,
        run: None,
        session: Some(counts(input)),
        models: vec![ModelUsage {
            model: "opus".into(),
            run: None,
            session: Some(counts(input)),
        }],
    }
}

#[test]
fn cumulative_totals_sum_to_the_last_total_not_their_sum() {
    let first = with_runs(snapshot(100), None, true);
    let second = with_runs(snapshot(140), Some(&first), false);
    let runs = [first.run.unwrap(), second.run.unwrap()];

    assert_eq!(runs, [counts(100), counts(40)]);
    assert_eq!(runs[0].plus(&runs[1]), counts(140));
    assert_eq!(second.models[0].run, Some(counts(40)));
}

#[test]
fn a_resume_without_a_checkpoint_or_a_reset_total_is_unknown() {
    let resumed = with_runs(snapshot(140), None, false);
    let reset = with_runs(snapshot(30), Some(&snapshot(140)), false);

    assert_eq!(resumed.run, None);
    assert_eq!(resumed.models[0].run, None);
    assert_eq!(reset.run, None);
}

#[test]
fn a_reported_run_is_kept_as_is() {
    let reported = Usage {
        run: Some(counts(7)),
        ..snapshot(140)
    };

    assert_eq!(
        with_runs(reported, Some(&snapshot(100)), false).run,
        Some(counts(7))
    );
}
