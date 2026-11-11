use std::path::PathBuf;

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

    fn write(&self, file: &str, json: &str) -> PathBuf {
        let path = self.root.path().join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, json).unwrap();

        path
    }

    fn allowed(&self, plist: Option<&Path>) -> Vec<String> {
        available_from(&SettingsRoots {
            managed: &self.dirs[0],
            plist,
            user: Some(&self.dirs[1]),
            cwd: &self.dirs[2],
        })
    }
}

const PERMISSIONS_ONLY: &str = r#"{"permissions":{"deny":["Read(./.env)"]}}"#;

#[test]
fn scopes_join_and_bad_files_are_skipped_without_managed_sources() {
    let fixture = Fixture::new();

    fixture.write(
        "user/settings.json",
        r#"{"availableModels":["opus"],"apiKeyHelper":"x"}"#,
    );
    fixture.write(
        "work/.claude/settings.json",
        r#"{"availableModels":["haiku"]}"#,
    );
    fixture.write("work/.claude/settings.local.json", "not json");

    assert_eq!(fixture.allowed(None), ["haiku", "opus"]);
}

#[test]
fn a_managed_list_replaces_user_and_project_lists() {
    let fixture = Fixture::new();

    fixture.write(
        "managed/managed-settings.json",
        r#"{"availableModels":["sonnet"]}"#,
    );
    fixture.write("user/settings.json", r#"{"availableModels":["opus"]}"#);
    fixture.write(
        "work/.claude/settings.json",
        r#"{"availableModels":["haiku"]}"#,
    );

    assert_eq!(fixture.allowed(None), ["sonnet"]);
}

#[test]
fn a_present_remote_source_hides_the_plist_list() {
    let fixture = Fixture::new();
    let plist = fixture.write("mdm/policy.json", r#"{"availableModels":["opus"]}"#);

    fixture.write("user/remote-settings.json", PERMISSIONS_ONLY);
    fixture.write("user/settings.json", r#"{"availableModels":["haiku"]}"#);

    assert_eq!(fixture.allowed(Some(&plist)), ["haiku"]);
}

#[test]
fn the_top_managed_list_wins_over_a_lower_one() {
    let fixture = Fixture::new();
    let plist = fixture.write("mdm/policy.json", r#"{"availableModels":["opus"]}"#);

    fixture.write(
        "user/remote-settings.json",
        r#"{"availableModels":["sonnet"]}"#,
    );
    fixture.write(
        "managed/managed-settings.json",
        r#"{"availableModels":["haiku"]}"#,
    );

    assert_eq!(fixture.allowed(Some(&plist)), ["sonnet"]);
}

#[test]
fn merge_mode_takes_the_highest_list_whole_and_skips_lists_without_one() {
    let fixture = Fixture::new();
    let plist = fixture.write("mdm/policy.json", r#"{"availableModels":["opus"]}"#);

    fixture.write(
        "user/remote-settings.json",
        r#"{"managedSourcesBehavior":"merge","permissions":{}}"#,
    );
    fixture.write(
        "managed/managed-settings.json",
        r#"{"availableModels":["haiku"]}"#,
    );

    assert_eq!(fixture.allowed(Some(&plist)), ["opus"]);
}

#[test]
fn managed_files_and_drop_ins_join_as_one_source() {
    let fixture = Fixture::new();

    fixture.write(
        "managed/managed-settings.json",
        r#"{"availableModels":["opus"]}"#,
    );
    fixture.write(
        "managed/managed-settings.d/10.json",
        r#"{"availableModels":["haiku"]}"#,
    );

    assert_eq!(fixture.allowed(None), ["haiku", "opus"]);
}

#[test]
fn a_malformed_managed_list_still_hides_user_lists() {
    let fixture = Fixture::new();

    fixture.write(
        "managed/managed-settings.json",
        r#"{"availableModels":"opus"}"#,
    );
    fixture.write("user/settings.json", r#"{"availableModels":["haiku"]}"#);

    assert!(fixture.allowed(None).is_empty());
}
