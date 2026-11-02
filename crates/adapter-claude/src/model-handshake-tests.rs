use markhor_contract::model_list::ModelInfo;

use super::parse_models;

fn answer(models: &str) -> String {
    format!(
        r#"{{"type":"control_response","response":{{"subtype":"success","request_id":"markhor-commands","response":{{"account":{{"email":"a@b.c"}},"models":{models}}}}}}}"#
    )
}

fn models(line: &str) -> Vec<ModelInfo> {
    parse_models(line).unwrap().unwrap()
}

const LIST: &str = r#"[
  {"value":"default","displayName":"Default (recommended)","description":"Sonnet 5.5 · Efficient for routine tasks","supportedEffortLevels":["low","high"]},
  {"value":"opus","displayName":"Opus 5.5","description":"Best for everyday, complex tasks","supportedEffortLevels":["low","max"]},
  {"value":"haiku","displayName":"Haiku 5.5","description":"Fastest for quick answers"}
]"#;

#[test]
fn the_default_row_names_its_real_model() {
    let all = models(&answer(LIST));

    assert_eq!(all[0].id, "default");
    assert_eq!(all[0].label, "Default (Sonnet 5.5)");
    assert!(all[0].is_default);
}

#[test]
fn the_default_falls_back_to_its_resolved_model() {
    let row = r#"[{"value":"default","displayName":"Default","description":"","resolvedModel":"claude-sonnet-5-5"}]"#;

    assert_eq!(models(&answer(row))[0].label, "Default (claude-sonnet-5-5)");
}

#[test]
fn a_row_uses_the_display_name_and_its_efforts() {
    let all = models(&answer(LIST));

    assert_eq!(all[1].label, "Opus 5.5");
    assert!(!all[1].is_default);
    assert_eq!(
        all[1].efforts,
        Some(vec!["low".to_owned(), "max".to_owned()])
    );
    assert_eq!(all[2].efforts, None);
}

#[test]
fn the_1m_and_plan_rows_stay() {
    let all = models(&answer(LIST));
    let ids: Vec<&str> = all.iter().map(|each| each.id.as_str()).collect();

    assert!(ids.contains(&"opus[1m]"));
    assert!(ids.contains(&"opusplan"));
}

#[test]
fn a_row_the_list_already_has_is_not_repeated() {
    let list = r#"[{"value":"default","displayName":"Default","description":"Opus 5.5"},{"value":"opusplan","displayName":"Plan","description":""}]"#;
    let all = models(&answer(list));

    assert_eq!(all.iter().filter(|each| each.id == "opusplan").count(), 1);
}

#[test]
fn a_refused_handshake_is_an_error() {
    let refused = r#"{"type":"control_response","response":{"subtype":"error","request_id":"markhor-commands","error":"bad"}}"#;

    assert!(parse_models(refused).unwrap().is_err());
}

#[test]
fn someone_elses_answer_is_not_ours() {
    assert!(parse_models("not json").is_none());
    assert!(parse_models(r#"{"type":"control_response","response":{"request_id":"x"}}"#).is_none());
}

#[test]
fn a_changed_shape_is_an_error() {
    assert!(parse_models(&answer("{}")).unwrap().is_err());
    assert!(parse_models(&answer("[]")).unwrap().is_err());
}

#[tokio::test]
async fn a_silent_claude_still_gets_the_fixed_list_in_time() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    use markhor_contract::model_list::ModelSource;

    use super::probe_within;

    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("silent.sh");

    std::fs::write(&binary, "#!/bin/sh\nsleep 5\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();

    let started = Instant::now();
    let reply = probe_within(&binary, root.path(), None, Duration::from_millis(200));
    let probed = reply.await.unwrap().unwrap();

    assert_eq!(probed.source, ModelSource::Static);
    assert!(started.elapsed() < Duration::from_secs(2));
}
