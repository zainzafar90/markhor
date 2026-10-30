use super::*;

#[test]
fn the_managed_spec_launches_the_entry_with_no_shell_and_inherits_only_the_home_variable() {
    let spec = managed_spec(
        "/data/agents/antigravity/current/agy".into(),
        vec!["--uid=".into()],
    )
    .unwrap();

    assert_eq!(spec.id.as_str(), "antigravity");
    assert_eq!(spec.args, ["--uid="]);
    assert_eq!(spec.env_allow, ["GEMINI_HOME"]);
}

#[test]
fn a_relative_entry_is_refused() {
    assert!(managed_spec("agy".into(), Vec::new()).is_err());
}

#[test]
fn only_an_absolute_or_unset_home_variable_passes() {
    assert!(check_home(None).is_ok());
    assert!(check_home(Some("/home/a/.gemini".into())).is_ok());
    assert!(check_home(Some("~/.gemini".into())).is_err());
    assert!(check_home(Some("relative".into())).is_err());
    assert!(check_home(Some("".into())).is_err());
}
