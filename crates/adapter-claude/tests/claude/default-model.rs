use crate::args::{expected, run};
use crate::fake_claude::{FakeClaude, fake};

/* ANTHROPIC_MODEL beats every settings file */
fn configured(settings_model: &str) -> String {
    match std::env::var("ANTHROPIC_MODEL") {
        Ok(value) if !value.is_empty() => value,
        _ => settings_model.to_owned(),
    }
}

fn write(path: &std::path::Path, json: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, json).unwrap();
}

async fn default_resume_after_opus(fake: &FakeClaude) -> (String, Vec<String>) {
    let first = fake.request(false, Some("opus"));
    let session = first.native_session_id.0.clone();

    run(fake, first).await;

    let mut resumed = fake.request(true, None);

    resumed.native_session_id.0 = session.clone();

    (session, run(fake, resumed).await)
}

#[tokio::test]
async fn default_resume_without_any_configured_model_asks_for_claudes_default() {
    let fake = fake("replay", "text-turn.jsonl");
    let (session, args) = default_resume_after_opus(&fake).await;
    let model = configured("default");

    assert_eq!(args, expected(&["--resume", &session, "--model", &model]));
}

#[tokio::test]
async fn default_resume_keeps_the_user_settings_model_instead_of_claudes_default() {
    let fake = fake("replay", "text-turn.jsonl");

    write(&fake.config.join("settings.json"), r#"{"model":"haiku"}"#);

    let (session, args) = default_resume_after_opus(&fake).await;
    let model = configured("haiku");

    assert_eq!(args, expected(&["--resume", &session, "--model", &model]));
}

#[tokio::test]
async fn default_resume_prefers_local_then_project_settings_over_user_settings() {
    let fake = fake("replay", "text-turn.jsonl");
    let project = fake.cwd.join(".claude");

    write(&fake.config.join("settings.json"), r#"{"model":"haiku"}"#);
    write(&project.join("settings.json"), r#"{"model":"sonnet"}"#);

    let (session, project_args) = default_resume_after_opus(&fake).await;

    write(&project.join("settings.local.json"), r#"{"model":"opus"}"#);

    let (local_session, local_args) = default_resume_after_opus(&fake).await;

    assert_eq!(
        project_args,
        expected(&["--resume", &session, "--model", &configured("sonnet")])
    );
    assert_eq!(
        local_args,
        expected(&["--resume", &local_session, "--model", &configured("opus")])
    );
}
