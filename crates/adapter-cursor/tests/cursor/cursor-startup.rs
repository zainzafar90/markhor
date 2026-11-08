use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use markhor_adapter_cursor::CursorAdapter;
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};
use markhor_contract::agent_controls::PermissionMode;

use crate::fake_cursor::{FakeCursor, collect, ended, fake, fast_timeouts, fixtures};

/* the fake, but reporting another version */
fn versioned(fake: &FakeCursor, version: &str) -> PathBuf {
    let path = fake.root.path().join(format!("cursor-agent-{version}"));
    let real = fixtures().join("fake-cursor.sh");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo '{version}'; exit 0; }}\nexec '{}' \"$@\"\n",
        real.display()
    );

    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

    path
}

fn adapter(binary: PathBuf) -> CursorAdapter {
    CursorAdapter::new(Some(binary), fast_timeouts())
}

#[tokio::test]
async fn a_cursor_too_old_is_refused_with_an_upgrade_message() {
    let fake = fake("turn", "text-turn.jsonl");
    let refused = adapter(versioned(&fake, "2025.08.01-abc")).start_turn(fake.request(false, None));

    let Err(AdapterError::Unsupported(message)) = refused else {
        panic!("an old cursor-agent must be refused before spawn");
    };

    assert!(message.contains("too old"), "{message}");
    assert!(message.contains("cursor-agent update"), "{message}");
    assert!(!fake.log.join("pid").exists(), "it never ran a turn");
}

#[tokio::test]
async fn an_unreadable_version_does_not_block_the_turn() {
    let fake = fake("turn", "text-turn.jsonl");
    let garbled = versioned(&fake, "dev build");
    let cursor = adapter(garbled);
    let mut handle = cursor.start_turn(fake.request(false, None)).unwrap();
    let events = collect(&mut handle).await;

    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        ),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_missing_binary_is_reported_by_name() {
    let fake = fake("turn", "text-turn.jsonl");
    let missing = adapter(PathBuf::from("/no/such/cursor-agent"));
    let refused = missing.start_turn(fake.request(false, None));

    assert!(matches!(refused, Err(AdapterError::BinaryNotFound(_))));
}

#[tokio::test]
async fn requests_cursor_cannot_honour_are_refused_before_a_spawn() {
    let fake = fake("turn", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let mut ask = fake.request(false, None);

    ask.controls.permission_mode = PermissionMode::Ask;

    let mut effort = fake.request(false, None);

    effort.controls.effort = Some("high".into());

    let mut referenced = fake.request(false, None);

    referenced.references = vec![markhor_contract::project::ReferenceDir {
        path: "/reference".into(),
        hint: None,
    }];

    for request in [ask, effort, referenced] {
        assert!(matches!(
            adapter.start_turn(request),
            Err(AdapterError::InvalidRequest(_))
        ));
    }

    assert!(!fake.log.join("pid").exists());
}
