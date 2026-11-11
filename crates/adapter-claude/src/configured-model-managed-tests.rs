use super::*;

struct Fixture {
    root: tempfile::TempDir,
    dirs: [PathBuf; 3],
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::TempDir::new().unwrap();
        let dirs = ["managed", "user", "work"].map(|name| root.path().join(name));

        Self { root, dirs }
    }

    fn write(&self, file: &str, json: &str) {
        let path = self.root.path().join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, json).unwrap();
    }

    fn roots<'a>(&'a self, plist: Option<&'a Path>) -> SettingsRoots<'a> {
        SettingsRoots {
            managed: &self.dirs[0],
            plist,
            user: Some(&self.dirs[1]),
            cwd: &self.dirs[2],
        }
    }

    fn model(&self, plist: Option<&Path>) -> Option<String> {
        configured_model(None, &self.roots(plist))
    }
}

const PERMISSIONS_ONLY: &str = r#"{"permissions":{"deny":["Read(./.env)"]}}"#;

/* a json file stands in for the plist reader */
fn plist_with(fixture: &Fixture, body: &str) -> PathBuf {
    let path = fixture.root.path().join("mdm/policy.json");

    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, body).unwrap();

    path
}

#[test]
fn a_present_remote_source_hides_the_plist_model() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"model":"opus"}"#);

    fixture.write("user/remote-settings.json", PERMISSIONS_ONLY);
    fixture.write("user/settings.json", r#"{"model":"haiku"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("haiku".to_owned()));
}

#[test]
fn the_plist_alone_still_beats_user_settings() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"model":"opus"}"#);

    fixture.write("user/settings.json", r#"{"model":"haiku"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("opus".to_owned()));
}

#[test]
fn remote_with_a_model_beats_the_plist() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"model":"opus"}"#);

    fixture.write("user/remote-settings.json", r#"{"model":"fable"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("fable".to_owned()));
}

#[test]
fn control_keys_alone_do_not_make_a_source_present() {
    let fixture = Fixture::new();

    fixture.write(
        "user/remote-settings.json",
        r#"{"managedSourcesBehavior":"first-wins","wslInheritsWindowsSettings":true}"#,
    );
    fixture.write("managed/managed-settings.json", r#"{"model":"opus"}"#);

    assert_eq!(fixture.model(None), Some("opus".to_owned()));
}

#[test]
fn a_null_policy_key_is_not_present() {
    let fixture = Fixture::new();

    fixture.write("user/remote-settings.json", r#"{"model":null}"#);
    fixture.write("managed/managed-settings.json", r#"{"model":"opus"}"#);

    assert_eq!(fixture.model(None), Some("opus".to_owned()));
}

#[test]
fn managed_env_model_comes_from_any_admin_source() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"env":{"ANTHROPIC_MODEL":"opus"}}"#);

    fixture.write("user/remote-settings.json", PERMISSIONS_ONLY);
    fixture.write("user/settings.json", r#"{"model":"haiku"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("opus".to_owned()));
}

#[test]
fn merge_mode_applies_every_admin_source() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"model":"opus"}"#);

    fixture.write(
        "user/remote-settings.json",
        r#"{"managedSourcesBehavior":"merge","permissions":{}}"#,
    );
    fixture.write("user/settings.json", r#"{"model":"haiku"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("opus".to_owned()));
}

#[test]
fn merge_is_read_only_from_the_top_present_source() {
    let fixture = Fixture::new();
    let plist = plist_with(
        &fixture,
        r#"{"managedSourcesBehavior":"merge","model":"opus"}"#,
    );

    fixture.write("user/remote-settings.json", PERMISSIONS_ONLY);
    fixture.write("user/settings.json", r#"{"model":"haiku"}"#);

    assert_eq!(fixture.model(Some(&plist)), Some("haiku".to_owned()));
}

#[test]
fn thinking_follows_the_same_managed_source_rule() {
    let fixture = Fixture::new();
    let plist = plist_with(&fixture, r#"{"alwaysThinkingEnabled":false}"#);

    fixture.write("user/remote-settings.json", PERMISSIONS_ONLY);
    assert!(thinking_shown(&fixture.roots(Some(&plist))));

    std::fs::remove_file(fixture.root.path().join("user/remote-settings.json")).unwrap();
    assert!(!thinking_shown(&fixture.roots(Some(&plist))));

    fixture.write(
        "user/remote-settings.json",
        r#"{"managedSourcesBehavior":"merge","permissions":{}}"#,
    );
    assert!(!thinking_shown(&fixture.roots(Some(&plist))));
}
