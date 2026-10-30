use std::path::Path;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::acp_call::{await_response, refuse_request};
use crate::acp_init::{initialize_params, parse_init};
use crate::acp_io::{Conn, Recv};
use crate::acp_launch::spawn_agent;
use crate::acp_session::describe;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;
use crate::acp_wire::Incoming;

pub fn parse_commands(list: Option<&Value>) -> Vec<AgentCommand> {
    list.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let name = item.get("name").and_then(Value::as_str)?;
            let name = name.trim_start_matches('/');
            let description = item
                .get("description")
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty());

            (!name.is_empty()).then(|| AgentCommand {
                name: name.to_owned(),
                description: description.map(str::to_owned),
                kind: AgentCommandKind::Command,
            })
        })
        .collect()
}

fn from_notice(method: &str, params: &Value, found: &mut Option<Vec<AgentCommand>>) {
    let update = params.get("update");
    let kind = update.and_then(|update| update.get("sessionUpdate"));

    if method == "session/update"
        && kind.and_then(Value::as_str) == Some("available_commands_update")
    {
        *found = Some(parse_commands(
            update.and_then(|update| update.get("availableCommands")),
        ));
    }
}

pub fn probe_commands(
    spec: AcpAgentSpec,
    cwd: &Path,
    timeouts: Timeouts,
) -> ProbeReply<Vec<AgentCommand>> {
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_string_lossy().into_owned();

    runtime.spawn(async move {
        let answer = ask(&spec, &cwd, timeouts).await;

        if reply.send(answer).is_err() {
            tracing::debug!("acp command list answered after its caller left");
        }
    });

    receiver
}

async fn ask(
    spec: &AcpAgentSpec,
    cwd: &str,
    timeouts: Timeouts,
) -> Result<Vec<AgentCommand>, ProbeError> {
    let (mut group, pipes) =
        spawn_agent(spec, cwd, None).map_err(|error| ProbeError::Unavailable(error.to_string()))?;
    let mut conn = Conn::attach(pipes.stdin, pipes.stdout);
    let answer = list_commands(&mut conn, cwd, timeouts).await;

    drop(conn);
    group
        .stop(std::time::Duration::ZERO, timeouts.kill_grace)
        .await;

    answer.map_err(ProbeError::Failed)
}

async fn list_commands(
    conn: &mut Conn,
    cwd: &str,
    timeouts: Timeouts,
) -> Result<Vec<AgentCommand>, String> {
    let id = conn.request("initialize", &initialize_params());
    let init = await_response(conn, id, timeouts.initialize, |_, _| {})
        .await
        .map_err(|error| describe("initialize", &error))?;

    parse_init(&init)?;

    let mut found = None;
    let id = conn.request("session/new", &json!({ "cwd": cwd, "mcpServers": [] }));

    await_response(conn, id, timeouts.session_new, |method, params| {
        from_notice(method, params, &mut found);
    })
    .await
    .map_err(|error| describe("session/new", &error))?;

    /* commands arrive just after session/new */
    let settle = async {
        while found.is_none() {
            match conn.recv().await {
                Recv::Msg(Incoming::Notification { method, params }) => {
                    from_notice(&method, &params, &mut found);
                }
                Recv::Msg(Incoming::Request { id, method, .. }) => {
                    refuse_request(conn, &id, &method);
                }
                Recv::Msg(_) => {}
                Recv::Closed(_) => return,
            }
        }
    };

    if timeout(timeouts.probe_settle, settle).await.is_err() {
        tracing::debug!("agent sent no command list in time");
    }

    found.ok_or_else(|| "the agent did not list any commands".to_owned())
}

#[cfg(test)]
#[path = "acp-commands-tests.rs"]
mod tests;
