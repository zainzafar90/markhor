use super::*;
use crate::antigravity::layout::{current_dir, marker_path, marker_text};

fn args(id: &str) -> Pick<'_> {
    Pick {
        id,
        command: None,
        label: None,
    }
}

fn install_fake(data_dir: &Path) {
    let pin = current_pin().unwrap();
    let dir = current_dir(&agent_root(data_dir));

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(&pin.entry), "bin").unwrap();
    std::fs::write(marker_path(&dir), marker_text(&pin.version, &pin.sha256)).unwrap();
}

#[test]
fn only_a_bare_antigravity_id_uses_the_managed_install() {
    let dir = tempfile::tempdir().unwrap();
    let with_command = Pick {
        command: Some("/bin/agy"),
        ..args("antigravity")
    };

    assert!(plan_managed(args("hermes"), dir.path(), None).is_none());
    assert!(plan_managed(with_command, dir.path(), None).is_none());
    assert!(plan_managed(args("antigravity"), dir.path(), None).is_some());
}

#[test]
fn adding_before_the_install_says_to_install_first_and_downloads_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let error = plan_managed(args("antigravity"), dir.path(), None)
        .unwrap()
        .unwrap_err();

    assert!(error.contains("not installed"), "{error}");
    assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
}

#[test]
fn an_installed_agent_is_added_with_its_entry_and_the_home_variable_allowed() {
    let dir = tempfile::tempdir().unwrap();

    install_fake(dir.path());

    let spec = plan_managed(args("antigravity"), dir.path(), None)
        .unwrap()
        .unwrap();

    assert_eq!(spec.id.as_str(), "antigravity");
    assert_eq!(spec.label, "Antigravity");
    assert!(spec.command.starts_with(dir.path()));
    assert_eq!(spec.env_allow, ["GEMINI_HOME"]);
}

#[test]
fn a_relative_settings_folder_is_refused_before_anything_is_saved() {
    let dir = tempfile::tempdir().unwrap();

    install_fake(dir.path());

    let error = plan_managed(args("antigravity"), dir.path(), Some("rel".into()))
        .unwrap()
        .unwrap_err();

    assert!(error.contains("absolute"), "{error}");
}
