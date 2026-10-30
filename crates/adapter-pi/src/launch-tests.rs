use super::*;

#[test]
fn explicit_binary_beats_env_and_default() {
    let explicit = configured_binary(Some("/opt/pi".into()), Some("/env/pi".into()));
    let from_env = configured_binary(None, Some("/env/pi".into()));
    let fallback = configured_binary(None, Some(OsString::new()));

    assert_eq!(explicit, PathBuf::from("/opt/pi"));
    assert_eq!(from_env, PathBuf::from("/env/pi"));
    assert_eq!(fallback, PathBuf::from("pi"));
}

#[test]
fn session_ids_follow_pi_rules() {
    assert!(valid_session_id("0190f0a0-0000-7000-8000-000000000001"));
    assert!(valid_session_id("a.b_c"));

    for bad in ["", "-a", "a-", "a/b", "--session", "a b"] {
        assert!(!valid_session_id(bad), "{bad}");
    }
}

#[test]
fn the_origin_marker_is_the_only_env_the_command_adds() {
    let args = vec!["--mode".to_owned()];
    let plain = pi_command(Path::new("pi"), "/", &args, None, None);
    let marked = pi_command(Path::new("pi"), "/", &args, Some("chat-1"), None);
    let envs = |command: &Command| {
        command
            .as_std()
            .get_envs()
            .map(|(key, value)| (key.to_owned(), value.map(|v| v.to_owned())))
            .collect::<Vec<_>>()
    };

    assert!(envs(&plain).is_empty());
    assert_eq!(
        envs(&marked),
        [(
            OsString::from("MARKHOR_ORIGIN"),
            Some(OsString::from("chat-1"))
        )]
    );
    assert_eq!(
        plain.as_std().get_args().count(),
        marked.as_std().get_args().count()
    );
}

#[test]
fn an_account_folder_adds_only_the_pi_agent_dir_variable() {
    let args = vec!["--mode".to_owned()];
    let plain = pi_command(Path::new("pi"), "/", &args, None, None);
    let account = pi_command(
        Path::new("pi"),
        "/",
        &args,
        None,
        Some(Path::new("/accounts/work")),
    );
    let envs = |command: &Command| {
        command
            .as_std()
            .get_envs()
            .map(|(key, value)| (key.to_owned(), value.map(|v| v.to_owned())))
            .collect::<Vec<_>>()
    };

    assert!(envs(&plain).is_empty());
    assert_eq!(
        envs(&account),
        [(
            OsString::from("PI_CODING_AGENT_DIR"),
            Some(OsString::from("/accounts/work"))
        )]
    );
}
