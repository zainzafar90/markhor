use markhor_contract::ids::NativeSessionId;

use super::*;
use crate::test_request::request;

#[test]
fn a_new_turn_prints_forced_and_the_prompt_stays_out_of_argv() {
    let args = turn_args(&request(false, None, "-rf hello"));

    assert_eq!(args, ["-p", "--output-format", "stream-json", "--force"]);
}

#[test]
fn a_resumed_turn_names_its_chat_and_model() {
    let args = turn_args(&request(true, Some("sonnet-4-thinking"), "go"));

    assert_eq!(
        args[4..],
        [
            "--model",
            "sonnet-4-thinking",
            "--resume=11111111-2222-3333-4444-555555555555"
        ]
    );
}

#[test]
fn plan_mode_runs_read_only_without_force_and_no_turn_enables_the_sandbox() {
    let mut planning = request(false, None, "go");

    planning.controls.plan = markhor_contract::agent_controls::PlanMode::On;

    let args = turn_args(&planning);

    assert_eq!(args[3..], ["--mode", "plan", "--trust"]);
    assert!(!args.contains(&"--force".to_owned()));

    /* a write-blocking sandbox is unproven, so it is never asked for */
    for plan in [&planning, &request(true, Some("auto"), "go")] {
        assert!(!turn_args(plan).iter().any(|arg| arg.contains("sandbox")));
    }
}

#[test]
fn a_reference_folder_is_refused_because_cursor_cannot_keep_it_read_only() {
    let mut referenced = request(false, None, "go");

    referenced.references = vec![markhor_contract::project::ReferenceDir {
        path: "/reference".into(),
        hint: None,
    }];

    let Err(AdapterError::InvalidRequest(reason)) = validate_request(&referenced) else {
        panic!("references must be refused");
    };

    assert_eq!(reason, REFERENCES_REFUSED);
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
