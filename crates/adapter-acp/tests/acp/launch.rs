use serde_json::json;
use zenro_adapter_acp::AcpAdapter;
use zenro_contract::adapter::{Adapter, AdapterError};
use zenro_contract::project::ReferenceDir;

use crate::fake_acp::{FakeAcp, fast, run_to_end, start};

#[tokio::test]
async fn the_agent_runs_in_the_chat_folder_with_its_fixed_argv_and_the_origin_marker() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let mut request = fake.request("hi");

    request.spawn.origin = Some("chat-77".to_owned());

    let (_adapter, mut handle) = start(&fake, request);

    run_to_end(&mut handle).await;

    let info = fake.info();
    let cwd = std::fs::canonicalize(&fake.cwd).unwrap();
    let ran = std::fs::canonicalize(info["cwd"].as_str().unwrap()).unwrap();

    assert_eq!(ran, cwd);
    assert_eq!(info["argv"].as_array().unwrap().len(), 2);
    assert_eq!(info["env"]["ZENRO_ORIGIN"], "chat-77");
}

#[tokio::test]
async fn the_agent_gets_no_env_it_was_not_given() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;

    let info = fake.info();
    let names: Vec<&String> = info["env"].as_object().unwrap().keys().collect();
    let allowed = [
        "PATH",
        "HOME",
        "USER",
        "LOGNAME",
        "LANG",
        "LC_ALL",
        "LC_CTYPE",
        "TMPDIR",
        "TERM",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_CACHE_HOME",
        /* python adds these itself */
        "LC_CTYPE",
        "__CF_USER_TEXT_ENCODING",
        "PWD",
        "SHLVL",
        "_",
    ];

    for name in names {
        assert!(allowed.contains(&name.as_str()), "unexpected env {name}");
    }
}

#[tokio::test]
async fn the_agent_leads_its_own_process_group_and_the_handle_reports_it() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let leader = handle.process_group.unwrap();

    run_to_end(&mut handle).await;

    let info = fake.info();

    assert_eq!(info["pid"], info["pgid"], "not a group leader");
    assert_eq!(u64::from(leader), info["pgid"].as_u64().unwrap());
    /* SAFETY: reads this process's own group */
    assert_ne!(
        i64::from(unsafe { libc::getpgrp() }),
        info["pgid"].as_i64().unwrap()
    );
}

#[tokio::test]
async fn a_missing_binary_is_reported_before_any_turn_starts() {
    let fake = FakeAcp::new(json!({}));
    let mut spec = fake.spec();

    spec.command = "/nonexistent/hermes".into();

    let adapter = AcpAdapter::new(spec, fast()).unwrap();
    let error = adapter.start_turn(fake.request("hi")).err();

    assert!(matches!(error, Some(AdapterError::BinaryNotFound(_))));
}

#[tokio::test]
async fn reference_folders_are_refused_because_acp_cannot_keep_them_read_only() {
    let fake = FakeAcp::new(json!({}));
    let mut request = fake.request("hi");

    request.references = vec![ReferenceDir {
        path: fake.root.path().display().to_string(),
        hint: None,
    }];

    let error = fake.adapter().start_turn(request).err();

    assert!(matches!(error, Some(AdapterError::InvalidRequest(_))));
    assert!(fake.received().is_empty(), "an agent was started anyway");
}

#[tokio::test]
async fn a_blank_prompt_or_a_missing_folder_never_starts_a_process() {
    let fake = FakeAcp::new(json!({}));
    let mut blank = fake.request("   ");
    let mut missing = fake.request("hi");

    blank.text = "   ".to_owned();
    missing.cwd = "/nonexistent/folder".to_owned();

    for request in [blank, missing] {
        let error = fake.adapter().start_turn(request).err();

        assert!(matches!(error, Some(AdapterError::InvalidRequest(_))));
    }

    assert!(fake.received().is_empty());
}
