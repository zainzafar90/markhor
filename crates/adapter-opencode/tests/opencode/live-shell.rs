use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use markhor_adapter_opencode::{OpenCodeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

const PROMPT: &str = "Run this exact shell command and nothing else: `for i in 1 2 3 4 5; do echo line$i; sleep 1; done`. Then reply DONE.";

fn request(cwd: &str) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
        cwd: cwd.to_owned(),
        text: PROMPT.to_owned(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::FullAccess,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
    }
}

/* runs a real agent; spends tokens */
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn live_shell_output_streams_before_result() {
    let cwd = tempfile::TempDir::new().unwrap();
    let dir = cwd.path();

    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir)
            .status()
            .unwrap()
            .success()
    );

    let adapter = OpenCodeAdapter::new(Some(PathBuf::from("opencode")), Timeouts::default());
    let mut handle = adapter
        .start_turn(request(&dir.display().to_string()))
        .unwrap();
    let start = Instant::now();
    let mut events = Vec::new();

    while let Some(event) = tokio::time::timeout(Duration::from_secs(120), handle.events.recv())
        .await
        .unwrap()
    {
        eprintln!("EVENT +{:?} {event:?}", start.elapsed());
        events.push(event);
    }

    let call = events
        .iter()
        .find_map(|e| match e {
            AdapterEvent::ToolCall { tool_id, .. } => Some(tool_id.clone()),
            _ => None,
        })
        .expect("no tool call");
    let result = events
        .iter()
        .position(|e| matches!(e, AdapterEvent::ToolResult { tool_id, .. } if *tool_id == call))
        .expect("no result");
    let outputs: Vec<(usize, &str)> = events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e {
            AdapterEvent::ToolOutput { tool_id, delta, .. } if *tool_id == call => {
                Some((i, delta.as_str()))
            }
            _ => None,
        })
        .collect();
    let before: Vec<&str> = outputs
        .iter()
        .filter(|(i, _)| *i < result)
        .map(|(_, d)| *d)
        .collect();

    assert!(before.len() >= 2, "outputs before result: {before:?}");
    assert!(
        outputs.iter().all(|(i, _)| *i < result),
        "output after result"
    );

    let joined = before.concat();
    let mut at = 0;

    for n in 1..=5 {
        let needle = format!("line{n}");

        at += joined[at..]
            .find(&needle)
            .unwrap_or_else(|| panic!("{needle} missing in {joined:?}"))
            + needle.len();
    }
}
