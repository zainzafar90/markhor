use std::path::Path;
use std::time::{Duration, Instant};

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::launch::{model_ref, resolve_binary};
use crate::model_list_cli_run::run_models;

/* under the route's own five second deadline */
const CLI_LIMIT: Duration = Duration::from_secs(4);
const RETRY_WAIT: Duration = Duration::from_secs(1);

/* no server: models list from a private one */
pub fn probe_cli_models(
    binary: &Path,
    cwd: &Path,
    request_limit: Duration,
) -> ProbeReply<ProbedModels> {
    let binary = match resolve_binary(binary, std::env::var_os("PATH")) {
        Ok(found) => found,
        Err(error) => return probe_answer(Err(ProbeError::Unavailable(error.to_string()))),
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_path_buf();
    let limit = request_limit.min(CLI_LIMIT);

    runtime.spawn(async move {
        let answer = list_models_cli(&binary, &cwd, limit).await;

        if reply.send(answer).is_err() {
            tracing::debug!("opencode cli model list answered after its caller left");
        }
    });

    receiver
}

async fn list_models_cli(
    binary: &Path,
    cwd: &Path,
    limit: Duration,
) -> Result<ProbedModels, ProbeError> {
    let text = run_with_retry(binary, cwd, limit).await?;
    let models = parse_cli_models(&text);

    if models.is_empty() {
        return Err(ProbeError::Failed(
            "opencode models printed no models".to_owned(),
        ));
    }

    Ok(ProbedModels {
        source: ModelSource::Agent,
        models,
    })
}

/* "database is locked" clears in a moment */
async fn run_with_retry(binary: &Path, cwd: &Path, limit: Duration) -> Result<String, ProbeError> {
    let started = Instant::now();
    let first = run_models(binary, cwd, limit).await;

    if first.is_ok() || limit.saturating_sub(started.elapsed()) <= RETRY_WAIT {
        return first;
    }

    tokio::time::sleep(RETRY_WAIT).await;

    match limit.checked_sub(started.elapsed()) {
        Some(left) if !left.is_zero() => run_models(binary, cwd, left).await,
        _ => first,
    }
}

/* one provider/model per line; else not a model */
pub fn parse_cli_models(text: &str) -> Vec<ModelInfo> {
    let ids: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.contains(char::is_whitespace) && model_ref(line).is_some())
        .collect();
    let name = |id: &str| id.split_once('/').map_or(id, |(_, model)| model).to_owned();

    ids.iter()
        .map(|id| {
            let shared = ids.iter().filter(|other| name(other) == name(id)).count() > 1;
            let provider = id.split_once('/').map_or("", |(provider, _)| provider);

            ModelInfo {
                id: (*id).to_owned(),
                label: if shared {
                    format!("{} ({provider})", name(id))
                } else {
                    name(id)
                },
                is_default: false,
                efforts: None,
                context_window: None,
                accepts_images: None,
            }
        })
        .collect()
}

pub(crate) fn failed(message: String) -> ProbeError {
    ProbeError::Failed(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_list_cli_run::whole_lines;

    #[test]
    fn only_provider_slash_model_lines_are_models() {
        let text =
            "opencode-go/beam-free\n  openai/gpt-5.6  \n\nplain\nhas space/x y\n/lead\ntrail/\n";
        let ids: Vec<_> = parse_cli_models(text).into_iter().map(|m| m.id).collect();

        assert_eq!(ids, ["opencode-go/beam-free", "openai/gpt-5.6"]);
    }

    #[test]
    fn labels_drop_the_provider_unless_two_share_a_model() {
        let text = "opencode-go/beam-free\nagentrouter/glm-5.3\nopencode-go/glm-5.3\n";
        let labels: Vec<_> = parse_cli_models(text)
            .into_iter()
            .map(|m| m.label)
            .collect();

        assert_eq!(
            labels,
            [
                "beam-free",
                "glm-5.3 (agentrouter)",
                "glm-5.3 (opencode-go)"
            ]
        );
    }

    #[test]
    fn a_capped_read_drops_the_cut_line() {
        assert_eq!(whole_lines(b"a/b\nc/d\ne/"), "a/b\nc/d");
        assert_eq!(whole_lines(b"no-newline"), "");
    }
}
