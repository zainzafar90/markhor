use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use markhor_adapter_cursor::CursorAdapter;
use markhor_contract::adapter::{Adapter, ProbeError};
use markhor_contract::model_list::ModelSource;

use crate::fake_cursor::{fake, fast_timeouts};

fn script(dir: &std::path::Path, body: &str) -> PathBuf {
    let path = dir.join("cursor-agent-stub");

    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

    path
}

#[tokio::test]
async fn the_picker_lists_what_the_cli_lists_with_one_default() {
    let fake = fake("turn", "text-turn.jsonl");
    let reply = fake.adapter(fast_timeouts()).probe_models(&fake.cwd);
    let probed = reply.await.unwrap().unwrap();

    assert_eq!(probed.source, ModelSource::Agent);
    assert_eq!(probed.models.iter().filter(|m| m.is_default).count(), 1);
    assert!(
        probed
            .models
            .iter()
            .any(|m| m.id == "composer-2.5" || m.id == "gpt-5.2")
    );
}

#[tokio::test]
async fn a_cli_without_the_flag_is_unsupported_so_the_picker_keeps_default_only() {
    let fake = fake("turn", "text-turn.jsonl");
    let old = script(
        fake.root.path(),
        "echo \"error: unknown option '--list-models'\" >&2; exit 1",
    );
    let adapter = CursorAdapter::new(Some(old), fast_timeouts());

    assert_eq!(
        adapter.probe_models(&fake.cwd).await.unwrap(),
        Err(ProbeError::Unsupported)
    );
}

#[tokio::test]
async fn a_failing_or_empty_listing_is_a_failure_not_an_empty_picker() {
    let fake = fake("turn", "text-turn.jsonl");

    for body in [
        "echo 'Authentication required' >&2; exit 1",
        "echo 'Available models'",
    ] {
        let adapter = CursorAdapter::new(Some(script(fake.root.path(), body)), fast_timeouts());
        let answer = adapter.probe_models(&fake.cwd).await.unwrap();

        assert!(matches!(answer, Err(ProbeError::Failed(_))), "{body}");
    }
}
