use zenro_contract::harness::Harness;
use zenro_contract::usage::{TokenCounts, Usage};
use zenro_contract::usage_summary::{AgentUsageSummary, ModelUsageSummary};

/* a started run and its last run.usage */
#[derive(Debug, Clone, PartialEq)]
pub struct RunFacts {
    pub harness: Harness,
    pub started_model: String,
    pub usage: Option<Usage>,
}

/* run deltas only; missing delta counts unknown */
pub fn summarize(runs: Vec<RunFacts>) -> Vec<AgentUsageSummary> {
    let mut agents: Vec<AgentUsageSummary> = Vec::new();

    for run in runs {
        let index = match agents.iter().position(|a| a.harness == run.harness) {
            Some(index) => index,
            None => {
                agents.push(empty_agent(run.harness));
                agents.len() - 1
            }
        };
        let agent = &mut agents[index];
        let run_counts = run.usage.as_ref().and_then(|usage| usage.run);

        agent.runs += 1;
        tally(&mut agent.counts, &mut agent.unknown_runs, run_counts);

        match run.usage.filter(|usage| !usage.models.is_empty()) {
            Some(usage) => {
                for model in usage.models {
                    tally_model(&mut agent.models, &model.model, model.run);
                }
            }
            None => tally_model(&mut agent.models, &run.started_model, run_counts),
        }
    }

    for agent in &mut agents {
        agent.models.sort_by(|a, b| a.model.cmp(&b.model));
    }

    agents.sort_by_key(|agent| agent.harness.as_str());
    agents
}

fn empty_agent(harness: Harness) -> AgentUsageSummary {
    AgentUsageSummary {
        harness,
        runs: 0,
        unknown_runs: 0,
        counts: None,
        models: Vec::new(),
    }
}

fn tally_model(models: &mut Vec<ModelUsageSummary>, name: &str, counts: Option<TokenCounts>) {
    let index = match models.iter().position(|m| m.model == name) {
        Some(index) => index,
        None => {
            models.push(ModelUsageSummary {
                model: name.to_owned(),
                runs: 0,
                unknown_runs: 0,
                counts: None,
            });
            models.len() - 1
        }
    };
    let model = &mut models[index];

    model.runs += 1;
    tally(&mut model.counts, &mut model.unknown_runs, counts);
}

/* unknown plus known stays unknown, per field */
fn tally(total: &mut Option<TokenCounts>, unknown: &mut u64, counts: Option<TokenCounts>) {
    let Some(counts) = counts else {
        *unknown += 1;

        return;
    };

    *total = Some(total.map_or(counts, |sum| sum.plus(&counts)));
}

#[cfg(test)]
#[path = "usage-summary-fold-tests.rs"]
mod tests;
