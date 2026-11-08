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
fn the_sign_in_method_is_read_from_the_settings_file() {
    assert_eq!(
        settings_auth_method(r#"{"auth":{"type":"oauth-business"},"gcp":{}}"#),
        Some("oauth-business".to_owned())
    );
    assert_eq!(settings_auth_method(r#"{"auth":{}}"#), None);
    assert_eq!(settings_auth_method("not json"), None);
}

#[test]
fn only_the_google_account_method_or_none_is_supported() {
    assert!(check_auth_method(None).is_ok());
    assert!(check_auth_method(Some("oauth-personal")).is_ok());

    let note = check_auth_method(Some("oauth-business")).unwrap_err();

    assert!(note.contains("oauth-business"));
    assert!(note.contains("Google account"));
    assert!(check_auth_method(Some("gemini-api-key")).is_err());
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
