/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts */
use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelSource, ProbedModels};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::http::{Endpoint, encode_directory};
use crate::model_list::{PROBE_LIMIT, parse_models, read};
use crate::model_list_cli::probe_cli_models;
use crate::server::ServerSlot;

/* defaults differ per folder: the list marks none */
pub async fn list_models(
    endpoint: &Endpoint,
    directory: &str,
    limit: Duration,
) -> Result<ProbedModels, ProbeError> {
    let path = format!(
        "/api/model?location%5Bdirectory%5D={}",
        encode_directory(directory)
    );
    let all = read(endpoint, &path, Some(directory), limit)
        .await
        .map_err(ProbeError::Failed)?;

    Ok(ProbedModels {
        source: ModelSource::Agent,
        models: parse_models(&all).map_err(ProbeError::Failed)?,
    })
}

/* never starts a server; idle uses the CLI */
pub fn probe_models(
    server: &ServerSlot,
    binary: &Path,
    cwd: &Path,
    request_limit: Duration,
) -> ProbeReply<ProbedModels> {
    let Some(live) = server.running() else {
        return probe_cli_models(binary, cwd, request_limit);
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let limit = request_limit.min(PROBE_LIMIT);
    let directory = cwd.to_string_lossy().into_owned();

    runtime.spawn(async move {
        let answer = list_models(&live.endpoint, &directory, limit).await;

        if reply.send(answer).is_err() {
            tracing::debug!("opencode model list answered after its caller left");
        }
    });

    receiver
}
