use super::*;

#[test]
fn the_client_declines_the_file_system_and_terminal_and_names_itself_markhor() {
    let params = initialize_params();

    assert_eq!(params["protocolVersion"], 1);
    assert_eq!(params["clientInfo"]["name"], "markhor");
    assert_eq!(params["clientCapabilities"]["fs"]["readTextFile"], false);
    assert_eq!(params["clientCapabilities"]["fs"]["writeTextFile"], false);
    assert_eq!(params["clientCapabilities"]["terminal"], false);
}

#[test]
fn restore_abilities_come_from_what_the_agent_advertises() {
    let both = parse_init(&json!({
        "protocolVersion": 1,
        "agentCapabilities": {
            "loadSession": true,
            "sessionCapabilities": { "resume": {} },
            "promptCapabilities": { "image": true },
        },
    }));
    let neither = parse_init(&json!({ "protocolVersion": 1, "agentCapabilities": {} }));

    assert_eq!(
        both,
        Ok(AgentCaps {
            load_session: true,
            resume: true,
            close: false,
            image: true,
            auth_methods: Vec::new(),
            agent_name: None,
            ..AgentCaps::default()
        })
    );
    assert_eq!(neither, Ok(AgentCaps::default()));
}

#[test]
fn another_protocol_version_is_refused_with_both_versions_named() {
    let error = parse_init(&json!({ "protocolVersion": 2 })).unwrap_err();

    assert!(error.contains("version 2"), "{error}");
    assert!(parse_init(&json!({})).unwrap_err().contains("unknown"));
}

#[test]
fn the_real_antigravity_reply_reports_version_2_with_the_v1_shape_and_is_accepted() {
    /* ported from T3 Code (MIT): packages/effect-acp/test/fixtures/antigravity-initialize.json */
    let reply: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/antigravity-initialize.json"
    ))
    .unwrap();
    let caps = parse_init(&reply).unwrap();
    let ids: Vec<&str> = caps.auth_methods.iter().map(|m| m.id.as_str()).collect();

    assert_eq!(
        ids,
        [
            "oauth-personal",
            "oauth-business",
            "gemini-api-key",
            "agent-platform"
        ]
    );
    assert!(caps.load_session && caps.resume && caps.image);
    assert_eq!(caps.agent_name.as_deref(), Some("antigravity-acp"));
}

#[test]
fn a_version_2_reply_in_the_v2_shape_is_still_refused() {
    let error = parse_init(&json!({
        "protocolVersion": 2,
        "info": { "name": "newer" },
        "capabilities": {},
    }))
    .unwrap_err();

    assert!(error.contains("version 2"), "{error}");
}

#[test]
fn a_terminal_auth_method_keeps_its_args_and_another_kind_keeps_none() {
    let caps = parse_init(&json!({
        "protocolVersion": 1,
        "authMethods": [
            { "id": "login", "name": "Log in", "type": "terminal", "args": ["auth", "login"] },
            { "id": "key", "name": "API key" },
            { "name": "no id" },
        ],
    }))
    .unwrap();

    assert_eq!(caps.auth_methods.len(), 2);
    assert_eq!(
        caps.auth_methods[0].terminal_args,
        Some(vec!["auth".to_owned(), "login".to_owned()])
    );
    assert_eq!(caps.auth_methods[1].terminal_args, None);
}

#[test]
fn closing_sessions_is_known_only_when_advertised() {
    let advertised = parse_init(&json!({
        "protocolVersion": 1,
        "agentCapabilities": { "sessionCapabilities": { "close": {} } },
    }))
    .unwrap();

    assert!(advertised.close);
    assert!(!parse_init(&json!({ "protocolVersion": 1 })).unwrap().close);
}
