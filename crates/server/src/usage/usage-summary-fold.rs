use markhor_contract::harness::Harness;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness};
use markhor_contract::usage_summary::{AgentUsageSummary, ModelUsageSummary};

/* a started run and its last run.usage */
#[derive(Debug, Clone, PartialEq)]
pub struct RunFacts {
    pub harness: Harness,
    pub started_model: String,
    pub usage: Option<Usage>,
}

/* partial: counted, but sub-agent tokens missing */
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RunTally {
    pub runs: u64,
    pub unknown_runs: u64,
    pub partial_runs: u64,
    pub counts: Option<TokenCounts>,
}

impl RunTally {
    /* unknown plus known stays unknown, per field */
    pub fn add(&mut self, counts: Option<TokenCounts>, children_unknown: bool) {
        self.runs += 1;

        let Some(counts) = counts else {
            self.unknown_runs += 1;

            return;
        };

        if children_unknown {
            self.partial_runs += 1;
        }

        self.counts = Some(self.counts.map_or(counts, |sum| sum.plus(&counts)));
    }
}

pub fn children_unknown(usage: Option<&Usage>) -> bool {
    usage.is_some_and(|usage| usage.completeness == UsageCompleteness::ChildrenUnknown)
}

/* run deltas only; never session totals */
pub fn tally_runs(usages: impl IntoIterator<Item = Option<Usage>>) -> RunTally {
    let mut tally = RunTally::default();

    for usage in usages {
        tally.add(
            usage.as_ref().and_then(|u| u.run),
            children_unknown(usage.as_ref()),
        );
    }

    tally
}

type ModelTallies = Vec<(String, RunTally)>;

/* run deltas only; missing delta counts unknown */
pub fn summarize(runs: Vec<RunFacts>) -> Vec<AgentUsageSummary> {
    let mut agents: Vec<(Harness, RunTally, ModelTallies)> = Vec::new();

    for run in runs {
        let index = match agents.iter().position(|(h, _, _)| *h == run.harness) {
            Some(index) => index,
            None => {
                agents.push((run.harness, RunTally::default(), Vec::new()));
                agents.len() - 1
            }
        };
        let (_, agent, models) = &mut agents[index];
        let partial = children_unknown(run.usage.as_ref());
        let run_counts = run.usage.as_ref().and_then(|usage| usage.run);

        agent.add(run_counts, partial);

        match run.usage.filter(|usage| !usage.models.is_empty()) {
            Some(usage) => {
                for model in usage.models {
                    tally_model(models, &model.model).add(model.run, partial);
                }
            }
            None => tally_model(models, &run.started_model).add(run_counts, partial),
        }
    }

    let mut summaries: Vec<AgentUsageSummary> = agents.into_iter().map(agent_summary).collect();

    summaries.sort_by_key(|agent| agent.harness.as_str());
    summaries
}

fn tally_model<'a>(models: &'a mut ModelTallies, name: &str) -> &'a mut RunTally {
    let index = match models.iter().position(|(model, _)| model == name) {
        Some(index) => index,
        None => {
            models.push((name.to_owned(), RunTally::default()));
            models.len() - 1
        }
    };

    &mut models[index].1
}

fn agent_summary(
    (harness, tally, mut models): (Harness, RunTally, ModelTallies),
) -> AgentUsageSummary {
    models.sort_by(|a, b| a.0.cmp(&b.0));

    AgentUsageSummary {
        harness,
        runs: tally.runs,
        unknown_runs: tally.unknown_runs,
        partial_runs: tally.partial_runs,
        counts: tally.counts,
        models: models
            .into_iter()
            .map(|(model, tally)| ModelUsageSummary {
                model,
                runs: tally.runs,
                unknown_runs: tally.unknown_runs,
                partial_runs: tally.partial_runs,
                counts: tally.counts,
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "usage-summary-fold-tests.rs"]
mod tests;
