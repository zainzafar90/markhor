use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelSource, ProbedModels};
use tokio::process::Command;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::cursor_model_list::parse_models;

/* under the route's own five second deadline */
const LIST_LIMIT: Duration = Duration::from_secs(4);

pub fn probe_cursor_models(binary: &Path, cwd: &Path) -> ProbeReply<ProbedModels> {
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let (binary, cwd) = (binary.to_path_buf(), cwd.to_path_buf());

    runtime.spawn(async move {
        if reply.send(list(&binary, &cwd).await).is_err() {
            tracing::debug!("cursor model list answered after its caller left");
        }
    });

    receiver
}

async fn list(binary: &Path, cwd: &Path) -> Result<ProbedModels, ProbeError> {
    let mut command = Command::new(binary);

    command
        .arg("--list-models")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let child = command.spawn().map_err(|error| {
        tracing::warn!(%error, "cursor-agent --list-models could not start");

        ProbeError::Failed("cannot start cursor-agent".to_owned())
    })?;
    let output = timeout(LIST_LIMIT, child.wait_with_output())
        .await
        .map_err(|_| ProbeError::Failed("cursor-agent --list-models timed out".to_owned()))?
        .map_err(|error| {
            tracing::warn!(%error, "cursor-agent --list-models could not be read");

            ProbeError::Failed("cannot read cursor-agent's model list".to_owned())
        })?;

    if !output.status.success() {
        return Err(refusal(&String::from_utf8_lossy(&output.stderr)));
    }

    let models = parse_models(&String::from_utf8_lossy(&output.stdout));

    if models.is_empty() {
        return Err(ProbeError::Failed(
            "cursor-agent printed no models".to_owned(),
        ));
    }

    Ok(ProbedModels {
        source: ModelSource::Agent,
        models,
    })
}

/* a CLI without the flag is old, not broken */
fn refusal(stderr: &str) -> ProbeError {
    match stderr.contains("unknown option") {
        true => ProbeError::Unsupported,
        false => ProbeError::Failed("cursor-agent could not list models".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unknown_option_means_the_cli_cannot_list() {
        let old = refusal("error: unknown option '--list-models'\n");

        assert_eq!(old, ProbeError::Unsupported);
        assert!(matches!(
            refusal("Authentication required"),
            ProbeError::Failed(_)
        ));
    }
}
