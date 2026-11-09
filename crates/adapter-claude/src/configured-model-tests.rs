use super::*;

struct Home {
    root: tempfile::TempDir,
}

impl Home {
    fn new() -> Self {
        Self {
            root: tempfile::TempDir::new().unwrap(),
        }
    }

    fn dir(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn write(&self, file: &str, json: &str) {
        let path = self.dir(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, json).unwrap();
    }

    fn thinking_shown(&self) -> bool {
        let managed = self.dir("managed");
        let user = self.dir("user");
        let cwd = self.dir("work");

        thinking_shown(&SettingsRoots {
            managed: &managed,
            user: Some(&user),
            cwd: &cwd,
        })
    }

    fn resolve(&self, env_model: Option<&str>) -> Option<String> {
        let managed = self.dir("managed");
        let user = self.dir("user");
        let cwd = self.dir("work");
        let roots = SettingsRoots {
            managed: &managed,
            user: Some(&user),
            cwd: &cwd,
        };

        configured_model(env_model.map(OsString::from), &roots)
    }
}

#[test]
fn nothing_configured_leaves_claude_on_its_own_default() {
    assert_eq!(Home::new().resolve(None), None);
    assert_eq!(Home::new().resolve(Some("")), None);
}

#[test]
fn anthropic_model_env_beats_every_settings_file() {
    let home = Home::new();

    home.write("managed/managed-settings.json", r#"{"model":"opus"}"#);

    assert_eq!(home.resolve(Some("haiku")), Some("haiku".to_owned()));
}

#[test]
fn each_settings_file_beats_the_ones_below_it() {
    let home = Home::new();

    home.write(
        "user/settings.json",
        r#"{"model":"haiku","apiKeyHelper":"x"}"#,
    );
    assert_eq!(home.resolve(None), Some("haiku".to_owned()));

    home.write("work/.claude/settings.json", r#"{"model":"sonnet"}"#);
    assert_eq!(home.resolve(None), Some("sonnet".to_owned()));

    home.write("work/.claude/settings.local.json", r#"{"model":"opus"}"#);
    assert_eq!(home.resolve(None), Some("opus".to_owned()));

    home.write("managed/managed-settings.json", r#"{"model":"fable"}"#);
    assert_eq!(home.resolve(None), Some("fable".to_owned()));
}

#[test]
fn the_server_managed_cache_beats_the_managed_files() {
    let home = Home::new();

    home.write("managed/managed-settings.json", r#"{"model":"fable"}"#);
    home.write("user/remote-settings.json", r#"{"model":"opus"}"#);

    assert_eq!(home.resolve(None), Some("opus".to_owned()));
}

#[test]
fn a_server_managed_thinking_switch_is_honoured() {
    let home = Home::new();

    home.write(
        "user/remote-settings.json",
        r#"{"alwaysThinkingEnabled":false}"#,
    );

    assert!(!home.thinking_shown());
}

#[test]
fn a_file_without_a_valid_model_falls_through_to_the_next() {
    let home = Home::new();

    home.write("user/settings.json", r#"{"model":"haiku"}"#);
    home.write("work/.claude/settings.json", r#"{"permissions":{}}"#);
    home.write("work/.claude/settings.local.json", "not json");

    assert_eq!(home.resolve(None), Some("haiku".to_owned()));
}

#[test]
fn env_block_model_in_settings_beats_the_model_key() {
    let home = Home::new();

    home.write(
        "user/settings.json",
        r#"{"model":"haiku","env":{"ANTHROPIC_MODEL":"opus"}}"#,
    );

    assert_eq!(home.resolve(None), Some("opus".to_owned()));
}

#[test]
fn managed_drop_ins_beat_managed_settings_in_reverse_name_order() {
    let home = Home::new();

    home.write("managed/managed-settings.json", r#"{"model":"haiku"}"#);
    home.write(
        "managed/managed-settings.d/10-a.json",
        r#"{"model":"sonnet"}"#,
    );
    home.write(
        "managed/managed-settings.d/20-b.json",
        r#"{"model":"opus"}"#,
    );

    assert_eq!(home.resolve(None), Some("opus".to_owned()));
}

#[test]
fn a_worktree_also_reads_the_main_checkout_local_settings() {
    let home = Home::new();
    let git_dir = format!(
        "gitdir: {}/main/.git/worktrees/work\n",
        home.dir("").display()
    );

    home.write("main/.claude/settings.local.json", r#"{"model":"opus"}"#);
    home.write("work/.git", &git_dir);

    assert_eq!(home.resolve(None), Some("opus".to_owned()));

    home.write("work/.claude/settings.local.json", r#"{"model":"haiku"}"#);

    assert_eq!(home.resolve(None), Some("haiku".to_owned()));
}

#[test]
fn a_relative_gitdir_is_read_from_the_worktree() {
    let home = Home::new();

    home.write("main/.claude/settings.local.json", r#"{"model":"opus"}"#);
    home.write("work/.git", "gitdir: ../main/.git/worktrees/work\n");

    assert_eq!(home.resolve(None), Some("opus".to_owned()));
}

#[test]
fn thinking_is_shown_unless_a_settings_file_turns_it_off() {
    let home = Home::new();

    assert!(home.thinking_shown());

    home.write("user/settings.json", r#"{"alwaysThinkingEnabled":false}"#);

    assert!(!home.thinking_shown());
}

#[test]
fn the_nearest_thinking_setting_wins() {
    let home = Home::new();

    home.write("user/settings.json", r#"{"alwaysThinkingEnabled":false}"#);
    home.write(
        "work/.claude/settings.json",
        r#"{"alwaysThinkingEnabled":true}"#,
    );

    assert!(home.thinking_shown());
}
