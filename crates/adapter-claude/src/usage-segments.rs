use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness};

/* runs add up; session totals are cumulative */
pub fn joined(earlier: Usage, later: Usage) -> Usage {
    let complete = earlier.completeness == UsageCompleteness::Complete
        && later.completeness == UsageCompleteness::Complete;

    let completeness = match complete {
        true => UsageCompleteness::Complete,
        false => UsageCompleteness::ChildrenUnknown,
    };

    let mut models: Vec<ModelUsage> = later
        .models
        .into_iter()
        .map(
            |model| match earlier.models.iter().find(|e| e.model == model.model) {
                Some(before) => ModelUsage {
                    run: added(before.run, model.run),
                    ..model
                },
                None => model,
            },
        )
        .collect();

    let only_earlier: Vec<ModelUsage> = earlier
        .models
        .iter()
        .filter(|before| !models.iter().any(|model| model.model == before.model))
        .cloned()
        .collect();

    models.extend(only_earlier);

    Usage {
        scope: later.scope,
        completeness,
        run: added(earlier.run, later.run),
        session: later.session,
        models,
    }
}

/* unknown stays unknown: the server derives it */
fn added(earlier: Option<TokenCounts>, later: Option<TokenCounts>) -> Option<TokenCounts> {
    Some(earlier?.plus(&later?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::usage::UsageScope;

    fn counts(input: u64, output: u64) -> TokenCounts {
        TokenCounts {
            uncached_input_tokens: input,
            output_tokens: output,
            ..TokenCounts::default()
        }
    }

    fn usage(run: Option<TokenCounts>, models: Vec<(&str, u64)>) -> Usage {
        Usage {
            scope: UsageScope::Tree,
            completeness: UsageCompleteness::Complete,
            run,
            session: Some(counts(100, 50)),
            models: models
                .into_iter()
                .map(|(model, input)| ModelUsage {
                    model: model.to_owned(),
                    run: Some(counts(input, 0)),
                    session: None,
                })
                .collect(),
        }
    }

    #[test]
    fn segment_runs_add_while_the_session_total_is_the_latest() {
        let earlier = Usage {
            session: Some(counts(60, 20)),
            ..usage(Some(counts(3, 1)), vec![("opus", 3), ("haiku", 2)])
        };

        let both = joined(earlier, usage(Some(counts(40, 20)), vec![("opus", 40)]));

        assert_eq!(both.run, Some(counts(43, 21)));
        assert_eq!(both.session, Some(counts(100, 50)));
        assert_eq!(both.models[0].run, Some(counts(43, 0)));
        assert_eq!(both.models[1].model, "haiku");
    }

    #[test]
    fn an_unknown_run_stays_unknown() {
        let both = joined(usage(None, vec![]), usage(Some(counts(1, 1)), vec![]));

        assert_eq!(both.run, None);
    }
}
