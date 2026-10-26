use std::os::unix::fs::PermissionsExt;

use super::*;

fn args(id: &str) -> AcpAddArgs {
    AcpAddArgs {
        id: id.to_owned(),
        label: None,
        command: None,
        args: Vec::new(),
        env: Vec::new(),
        yes: false,
        data_dir: None,
    }
}

fn bin_dir(names: &[&str]) -> (tempfile::TempDir, OsString) {
    let dir = tempfile::tempdir().unwrap();

    for name in names {
        let path = dir.path().join(name);

        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let path = OsString::from(dir.path());

    (dir, path)
}

#[test]
fn a_preset_is_only_suggested_until_the_person_confirms_it() {
    let (_dir, path) = bin_dir(&["hermes"]);
    let error = plan_add(&args("hermes"), Some(path.clone())).unwrap_err();

    assert!(error.contains("suggested command: hermes acp"), "{error}");
    assert!(error.contains("--yes"), "{error}");

    let confirmed = AcpAddArgs {
        yes: true,
        ..args("hermes")
    };
    let spec = plan_add(&confirmed, Some(path)).unwrap();

    assert_eq!(spec.label, "Hermes");
    assert_eq!(spec.args, ["acp"]);
    assert!(spec.command.is_absolute());
}

#[test]
fn the_gemini_suggestion_says_its_flag_is_unverified() {
    let error = plan_add(&args("gemini"), None).unwrap_err();

    assert!(error.contains("unverified"), "{error}");
}

#[test]
fn an_unknown_id_without_a_command_lists_the_known_ids() {
    let error = plan_add(&args("cursor"), None).unwrap_err();

    assert!(error.contains("hermes, gemini, grok, devin"), "{error}");
}

#[test]
fn an_explicit_command_needs_no_confirmation_and_keeps_args_and_env_in_order() {
    let (_dir, path) = bin_dir(&["mine"]);
    let explicit = AcpAddArgs {
        command: Some("mine".to_owned()),
        args: vec!["--stdio".to_owned(), "-v".to_owned()],
        env: vec!["MINE_HOME".to_owned()],
        ..args("mine")
    };
    let spec = plan_add(&explicit, Some(path)).unwrap();

    assert_eq!(spec.args, ["--stdio", "-v"]);
    assert_eq!(spec.env_allow, ["MINE_HOME"]);
    assert_eq!(spec.label, "mine");
}

#[test]
fn a_relative_path_or_a_missing_binary_is_refused_and_a_shell_word_is_just_a_name() {
    let (_dir, path) = bin_dir(&[]);

    for command in ["./hermes", "bin/hermes", "hermes", "hermes; rm -rf /"] {
        assert!(
            resolve_command(command, Some(path.clone())).is_err(),
            "{command}"
        );
    }
}

#[test]
fn a_bad_id_is_refused_before_anything_is_resolved() {
    assert!(plan_add(&args("../x"), None).is_err());
}

#[test]
fn list_and_remove_round_trip_through_the_config_file() {
    let dir = tempfile::tempdir().unwrap();
    let (_bin, path) = bin_dir(&["mine"]);
    let explicit = AcpAddArgs {
        command: Some("mine".to_owned()),
        ..args("mine")
    };

    add_agent(dir.path(), plan_add(&explicit, Some(path)).unwrap()).unwrap();

    assert!(list(dir.path()).unwrap().starts_with("mine\tmine\t"));
    assert!(remove_agent(dir.path(), &AcpAgentId::parse("mine").unwrap()).unwrap());
    assert_eq!(list(dir.path()).unwrap(), "no ACP agents");
}
