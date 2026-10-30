use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

use super::*;

fn request(resume: bool, model: Option<&str>, text: &str) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: std::env::temp_dir().display().to_string(),
        text: text.to_owned(),
        images: Vec::new(),
        model: model.map(str::to_owned),
        native_session_id: NativeSessionId("11111111-2222-3333-4444-555555555555".into()),
        resume,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::FullAccess,
            plan: PlanMode::Off,
            effort: None,
        },
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
    }
}

#[test]
fn a_new_turn_prints_forced_with_the_prompt_after_the_dashes() {
    let args = turn_args(&request(false, None, "-rf hello"));

    assert_eq!(
        args,
        [
            "-p",
            "--output-format",
            "stream-json",
            "--force",
            "--",
            "-rf hello"
        ]
    );
}

#[test]
fn a_resumed_turn_names_its_chat_and_model() {
    let args = turn_args(&request(true, Some("sonnet-4-thinking"), "go"));

    assert_eq!(
        args[4..],
        [
            "--model",
            "sonnet-4-thinking",
            "--resume=11111111-2222-3333-4444-555555555555",
            "--",
            "go"
        ]
    );
}

#[test]
fn a_large_prompt_stays_out_of_argv() {
    let args = turn_args(&request(false, None, &"x".repeat(ARG_PROMPT_MAX + 1)));

    assert!(!args.iter().any(|arg| arg == "--"));
}

#[test]
fn bad_requests_are_refused_before_a_spawn() {
    let mut images = request(false, None, "go");
    images.images = vec![markhor_contract::turn_input::TurnImage {
        path: "/tmp/a.png".into(),
        mime: "image/png".into(),
        name: "a.png".into(),
    }];

    assert!(validate_request(&request(false, None, "go")).is_ok());
    assert!(validate_request(&request(false, None, "  ")).is_err());
    assert!(validate_request(&request(false, Some("--force"), "go")).is_err());
    assert!(validate_request(&request(true, None, "go")).is_ok());
    assert!(validate_request(&images).is_err());

    let mut bad_id = request(true, None, "go");

    bad_id.native_session_id = NativeSessionId("--evil".into());

    assert!(
        validate_request(&bad_id).is_ok(),
        "a dash is fine inside --resume="
    );

    bad_id.native_session_id = NativeSessionId("a b".into());

    assert!(validate_request(&bad_id).is_err());
}

#[test]
fn the_binary_is_found_by_env_then_cursor_agent_then_agent() {
    let dir = tempfile::tempdir().unwrap();
    let path = std::env::join_paths([dir.path()]).ok();

    assert!(resolve_binary(None, path.clone()).is_err());

    for name in ["agent", "cursor-agent"] {
        let file = dir.path().join(name);

        std::fs::write(&file, "#!/bin/sh\n").unwrap();

        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(resolve_binary(None, path.clone()).unwrap(), file);
    }

    assert!(resolve_binary(Some(Path::new("/no/such/cursor")), path).is_err());
    assert_eq!(configured_binary(None, Some("".into())), None);
}
