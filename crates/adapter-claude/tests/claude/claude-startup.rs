use std::os::unix::fs::PermissionsExt;

use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_adapter_claude::ClaudeAdapter;
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus, TurnHandle};
use markhor_contract::agent_controls::PermissionMode;

#[tokio::test]
async fn an_old_claude_is_refused_with_an_update_message_before_spawning() {
    let fake = fake("replay", "text-turn.jsonl");
    let old = tempfile::TempDir::new().unwrap();
    let binary = old.path().join("claude");

    std::fs::write(&binary, "#!/bin/sh\necho '2.0.14 (Claude Code)'\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let adapter = ClaudeAdapter::new(Some(binary), fast_timeouts());
    let Err(AdapterError::Unsupported(error)) = adapter.start_turn(fake.request(false, None))
    else {
        panic!("an old CLI must be refused");
    };

    assert!(
        error.contains(
            "Claude Code 2.0.14 is too old for Markhor. Update to 2.1.0 or newer (claude update)."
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

fn blocked(mode: PermissionMode, settings: &str) -> Result<TurnHandle, AdapterError> {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.controls.permission_mode = mode;
    std::fs::write(fake.config.join("settings.json"), settings).unwrap();

    let started = fake.adapter(fast_timeouts()).start_turn(request);

    assert!(!fake.log.join("spawns").exists(), "the CLI was spawned");

    started
}

fn refusal(started: Result<TurnHandle, AdapterError>) -> String {
    match started {
        Err(AdapterError::InvalidRequest(error)) => error,
        Err(other) => panic!("wrong error: {other}"),
        Ok(_) => panic!("a blocked mode must be refused before spawning"),
    }
}

#[tokio::test]
async fn full_access_turned_off_by_a_claude_setting_is_refused_with_its_reason() {
    let settings = r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#;
    let error = refusal(blocked(PermissionMode::FullAccess, settings));

    assert!(error.contains("Full access"), "{error}");
    assert!(error.contains("disableBypassPermissionsMode"), "{error}");
    assert!(error.contains("settings.json"), "{error}");
}

#[tokio::test]
async fn auto_turned_off_by_a_claude_setting_is_refused_with_its_reason() {
    let error = refusal(blocked(
        PermissionMode::Auto,
        r#"{"disableAutoMode":"disable"}"#,
    ));

    assert!(error.contains("disableAutoMode"), "{error}");
}

#[tokio::test]
async fn ask_mode_still_starts_when_full_access_and_auto_are_turned_off() {
    let settings =
        r#"{"disableAutoMode":"disable","permissions":{"disableBypassPermissionsMode":"disable"}}"#;
    let fake = fake("replay", "text-turn.jsonl");

    std::fs::write(fake.config.join("settings.json"), settings).unwrap();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}
