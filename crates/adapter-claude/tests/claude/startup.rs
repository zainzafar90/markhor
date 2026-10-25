use std::os::unix::fs::PermissionsExt;

use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use zenro_adapter_claude::ClaudeAdapter;
use zenro_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};

#[tokio::test]
async fn an_old_claude_is_refused_with_an_update_message_before_spawning() {
    let fake = fake("replay", "text-turn.jsonl");
    let old = tempfile::TempDir::new().unwrap();
    let binary = old.path().join("claude");

    std::fs::write(&binary, "#!/bin/sh\necho '2.0.14 (Claude Code)'\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let adapter = ClaudeAdapter::new(Some(binary), fast_timeouts());
    let Err(AdapterError::Spawn(error)) = adapter.start_turn(fake.request(false, None)) else {
        panic!("an old CLI must be refused");
    };

    assert!(
        error.contains(
            "Claude Code 2.0.14 is too old for Zenro. Update to 2.1.0 or newer (claude update)."
        ),
        "{error}"
    );
}

#[tokio::test]
async fn a_crash_keeps_its_stderr_tail_and_exit_status_despite_bad_bytes() {
    let fake = fake("stderr-exit", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let AdapterEvent::Ended { status, error } = ended(&events) else {
        unreachable!();
    };
    let error = error.clone().unwrap_or_default();

    assert_eq!(*status, TurnEndStatus::Unknown);
    assert!(error.contains("exited with status 1"), "{error}");
    assert!(error.contains("bad \u{fffd} byte"), "{error}");
    assert!(error.contains("error: unknown option --effort"), "{error}");
}
