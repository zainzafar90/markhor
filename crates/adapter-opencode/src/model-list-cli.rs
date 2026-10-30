use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use tokio::io::{AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStdout, Command};
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::group::ProcessGroup;
use crate::launch::{model_ref, resolve_binary};

/* under the route's own five second deadline */
const CLI_LIMIT: Duration = Duration::from_secs(4);
const REAP_LIMIT: Duration = Duration::from_secs(2);
const OUTPUT_CAP: usize = 64 * 1024;

/* no server runs: `opencode models` lists them from a private one */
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
    let text = run_models(binary, cwd, limit).await?;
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

/* one provider/model per line; anything else is not a model */
pub fn parse_cli_models(text: &str) -> Vec<ModelInfo> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.contains(char::is_whitespace) && model_ref(line).is_some())
        .map(|id| ModelInfo {
            id: id.to_owned(),
            label: id.to_owned(),
            is_default: false,
            efforts: None,
        })
        .collect()
}

async fn run_models(binary: &Path, cwd: &Path, limit: Duration) -> Result<String, ProbeError> {
    let mut command = Command::new(binary);

    command
        .args(["models", "--standalone"])
        .current_dir(cwd)
        .env("OPENCODE_CLIENT", "markhor")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|error| failed(format!("cannot start opencode models: {error}")))?;
    /* dropping it kills the whole group */
    let group = child.id().map(ProcessGroup::from_leader).transpose();
    let Some(stdout) = child.stdout.take() else {
        return Err(failed("opencode models has no output pipe".to_owned()));
    };
    let ran = timeout(limit, read_and_wait(stdout, &mut child)).await;

    /* the private server may outlive the leader */
    match &group {
        Ok(Some(group)) => group.kill(),
        _ => {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not stop unowned opencode models");
            }
        }
    }

    let reaped = timeout(REAP_LIMIT, child.wait()).await.is_ok();

    if let (Ok(Some(group)), true) = (group, reaped) {
        group.release();
    }

    match ran {
        Err(_) => Err(failed(format!(
            "opencode models timed out after {}s",
            limit.as_secs()
        ))),
        Ok(Err(error)) => Err(error),
        Ok(Ok(text)) => Ok(text),
    }
}

/* a capped read stops early; the exit code then means nothing */
async fn read_and_wait(stdout: ChildStdout, child: &mut Child) -> Result<String, ProbeError> {
    let mut kept = Vec::new();
    let read = BufReader::new(stdout)
        .take(OUTPUT_CAP as u64)
        .read_to_end(&mut kept)
        .await
        .map_err(|error| failed(format!("cannot read opencode models: {error}")))?;

    if read >= OUTPUT_CAP {
        return Ok(whole_lines(&kept));
    }

    let status = child
        .wait()
        .await
        .map_err(|error| failed(format!("cannot wait for opencode models: {error}")))?;

    exit_ok(status)?;

    Ok(String::from_utf8_lossy(&kept).into_owned())
}

/* a cut line could be a different model's id */
fn whole_lines(bytes: &[u8]) -> String {
    let end = bytes.iter().rposition(|byte| *byte == b'\n').unwrap_or(0);

    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn exit_ok(status: ExitStatus) -> Result<(), ProbeError> {
    if status.success() {
        return Ok(());
    }

    let code = status
        .code()
        .map_or("signal".to_owned(), |code| code.to_string());

    Err(failed(format!("opencode models failed (exit {code})")))
}

fn failed(message: String) -> ProbeError {
    ProbeError::Failed(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_provider_slash_model_lines_are_models() {
        let text =
            "opencode-go/beam-free\n  openai/gpt-5.6  \n\nplain\nhas space/x y\n/lead\ntrail/\n";
        let ids: Vec<_> = parse_cli_models(text).into_iter().map(|m| m.id).collect();

        assert_eq!(ids, ["opencode-go/beam-free", "openai/gpt-5.6"]);
    }

    #[test]
    fn a_capped_read_drops_the_cut_line() {
        assert_eq!(whole_lines(b"a/b\nc/d\ne/"), "a/b\nc/d");
        assert_eq!(whole_lines(b"no-newline"), "");
    }
}
