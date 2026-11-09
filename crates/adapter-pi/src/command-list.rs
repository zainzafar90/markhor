/* ported from T3 Code (MIT): packages/provider-pi/src/server/commands.test.ts (test shape) */
use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind, compact_command};
use markhor_contract::agent_stdout_lines::AgentLines;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWriteExt};
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::extension::GUARD_COMMAND;
use crate::launch::{resolve_binary, spawn_pi};
use crate::wire::{COMMANDS_ID, Frame, command_line, parse_frame, text_at};

const PROBE_LIMIT: Duration = Duration::from_secs(4);
const ARGS: [&str; 3] = ["--mode", "rpc", "--no-session"];

fn command(item: &Value) -> Option<AgentCommand> {
    let name = text_at(item, "/name");
    let kind = match text_at(item, "/source") {
        "skill" => AgentCommandKind::Skill,
        _ => AgentCommandKind::Command,
    };
    let description = Some(text_at(item, "/description")).filter(|text| !text.trim().is_empty());

    (!name.is_empty() && name != GUARD_COMMAND).then(|| AgentCommand {
        name: name.to_owned(),
        description: description.map(str::to_owned),
        kind,
    })
}

/* get_commands lacks built-ins; Markhor routes /compact */
pub fn listed(data: &Value) -> Result<Vec<AgentCommand>, String> {
    let items = data
        .pointer("/commands")
        .and_then(Value::as_array)
        .ok_or("pi's get_commands has no command list")?;
    let mut commands = vec![compact_command()];

    commands.extend(items.iter().filter_map(command));

    Ok(commands)
}

/* AgentLines caps line length */
async fn read_answer(lines: &mut AgentLines<impl AsyncRead + Unpin>) -> Result<Value, String> {
    while let Some(line) = lines
        .next_line()
        .await
        .map_err(|e| format!("cannot read pi: {e}"))?
    {
        if let Ok(Frame::Response { id, outcome }) = parse_frame(&line)
            && id == COMMANDS_ID
        {
            return outcome.map_err(|error| format!("pi get_commands failed: {error}"));
        }
    }

    Err("pi exited before answering get_commands".to_owned())
}

async fn ask(
    binary: PathBuf,
    cwd: PathBuf,
    timeouts: Timeouts,
) -> Result<Vec<AgentCommand>, ProbeError> {
    let cwd = cwd.to_string_lossy().into_owned();
    let args = ARGS.map(str::to_owned);
    let mut group = spawn_pi(&binary, &cwd, &args, None, None)
        .map_err(|e| ProbeError::Failed(e.to_string()))?;
    let (Some(mut stdin), Some(stdout), _) = group.pipes() else {
        return Err(ProbeError::Failed("pi has no pipes".to_owned()));
    };
    let line = format!("{}\n", command_line(COMMANDS_ID, "get_commands"));
    let mut lines = AgentLines::new(stdout);
    let answer = match stdin.write_all(line.as_bytes()).await {
        Ok(()) => timeout(PROBE_LIMIT, read_answer(&mut lines))
            .await
            .unwrap_or_else(|_| Err("pi did not answer get_commands".to_owned())),
        Err(error) => Err(format!("cannot write to pi: {error}")),
    };

    /* stdin EOF asks pi to exit */
    drop(stdin);
    group.stop(&timeouts).await;

    answer
        .and_then(|data| listed(&data))
        .map_err(ProbeError::Failed)
}

pub fn probe_commands(
    configured: &Path,
    cwd: &Path,
    timeouts: Timeouts,
) -> ProbeReply<Vec<AgentCommand>> {
    let binary = match resolve_binary(configured, std::env::var_os("PATH")) {
        Ok(binary) => binary,
        Err(error) => return probe_answer(Err(ProbeError::Unavailable(error.to_string()))),
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_path_buf();

    runtime.spawn(async move {
        if reply.send(ask(binary, cwd, timeouts).await).is_err() {
            tracing::debug!("pi command list answered after its caller left");
        }
    });

    receiver
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn skills_are_marked_and_the_reference_guard_never_shows() {
        let data = json!({ "commands": [
            { "name": "fix-tests", "description": "Fix failing tests", "source": "prompt" },
            { "name": "skill:pdf", "source": "skill" },
            { "name": GUARD_COMMAND, "source": "extension" },
        ] });
        let commands = listed(&data).unwrap();
        let names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();

        assert_eq!(names, ["compact", "fix-tests", "skill:pdf"]);
        assert_eq!(commands[2].kind, AgentCommandKind::Skill);
        assert_eq!(commands[2].description, None);
        assert!(listed(&json!({})).is_err());
    }

    #[test]
    fn recorded_skill_and_extension_entries_list_with_their_descriptions() {
        let data = json!({ "commands": [
            { "name": "skill:global-review", "description": "Review changes.", "source": "skill",
              "sourceInfo": { "path": "/home/test/.agents/skills/global-review/SKILL.md", "scope": "user" } },
            { "name": "hello", "description": "Say hello.", "source": "extension" },
        ] });
        let commands = listed(&data).unwrap();

        assert_eq!(commands[1].kind, AgentCommandKind::Skill);
        assert_eq!(commands[1].description.as_deref(), Some("Review changes."));
        assert_eq!(commands[2].name, "hello");
        assert_eq!(commands[2].kind, AgentCommandKind::Command);
    }
}

#[cfg(test)]
#[path = "command-list-cap-tests.rs"]
mod cap_tests;
