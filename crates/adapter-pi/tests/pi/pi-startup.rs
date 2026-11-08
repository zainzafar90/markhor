use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use markhor_adapter_pi::{PiAdapter, PiDirs};
use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent, TurnEndStatus};

use crate::fake_pi::{FakePi, collect, ended, fake, fast_timeouts, fixtures};

/* the fake, but reporting another version */
fn versioned(fake: &FakePi, version: &str) -> PathBuf {
    let path = fake.root.path().join(format!("pi-{version}"));
    let real = fixtures().join("fake-pi.sh");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo '{version}'; exit 0; }}\nexec '{}' \"$@\"\n",
        real.display()
    );

    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

    path
}

fn adapter(fake: &FakePi, binary: &Path) -> PiAdapter {
    let dirs = PiDirs::new(Some(fake.agent.clone().into()), None, None);

    PiAdapter::new(Some(binary.to_path_buf()), fast_timeouts(), dirs)
}

#[tokio::test]
async fn a_pi_too_old_for_disposition_is_refused_with_an_upgrade_message() {
    let fake = fake("turn", "text-turn.jsonl");
    let old = versioned(&fake, "0.98.4");
    let refused = adapter(&fake, &old).start_turn(fake.request(false, None));

    let Err(AdapterError::Unsupported(message)) = refused else {
        panic!("an old pi must be refused before spawn");
    };

    assert!(message.contains("pi 0.98.4 is too old"), "{message}");
    assert!(message.contains("0.99.0 or newer"), "{message}");
    assert!(!fake.log.join("spawns").exists(), "pi never ran a turn");
}

#[tokio::test]
async fn an_unreadable_version_does_not_block_the_turn() {
    let fake = fake("turn", "text-turn.jsonl");
    let garbled = versioned(&fake, "pi (dev build)");
    let pi = adapter(&fake, &garbled);
    let mut handle = pi.start_turn(fake.request(false, None)).unwrap();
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
async fn an_early_exit_reports_its_status_and_stderr_even_with_bad_bytes() {
    let fake = fake("broken", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    let AdapterEvent::Ended { status, error } = ended(&events) else {
        unreachable!();
    };
    let error = error.clone().unwrap_or_default();

    assert_eq!(*status, TurnEndStatus::Failed);
    assert!(error.contains("exited with status 2"), "{error}");
    assert!(error.contains("\u{fffd} bad model"), "{error}");
    assert!(
        error.contains("startup failed"),
        "the drain read past the bad byte"
    );
}
