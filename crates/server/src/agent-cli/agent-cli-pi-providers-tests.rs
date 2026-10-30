use super::{auth_provider_names, providers_to_check, read_auth_text};

#[test]
fn a_good_file_gives_its_key_names_only() {
    let text = r#"{"radius":{"type":"oauth","access":"x"},"moonshotai":{"key":"y"}}"#;

    assert_eq!(auth_provider_names(text), ["moonshotai", "radius"]);
}

#[test]
fn bad_json_or_a_non_object_gives_nothing() {
    for text in ["{", "", "[1,2]", "\"radius\""] {
        assert!(auth_provider_names(text).is_empty(), "{text}");
    }
}

#[test]
fn unsafe_names_are_dropped() {
    let text = r#"{"--help":{},"a b":{},"x;rm":{},"":{},"-lead":{},"ok-1.2_x":{}}"#;

    assert_eq!(auth_provider_names(text), ["ok-1.2_x"]);
}

#[test]
fn an_oversized_file_is_ignored_and_names_are_bounded() {
    let big = format!(r#"{{"radius":{{"pad":"{}"}}}}"#, "a".repeat(70 * 1024));
    let many: Vec<String> = (0..40).map(|n| format!(r#""p{n:02}":{{}}"#)).collect();

    assert!(auth_provider_names(&big).is_empty());
    assert_eq!(
        auth_provider_names(&format!("{{{}}}", many.join(","))).len(),
        16
    );
}

#[test]
fn the_fixed_list_stays_first_without_repeats() {
    let all = providers_to_check(Some(r#"{"openai":{},"radius":{}}"#));

    assert_eq!(all.len(), 6);
    assert_eq!(all.last().map(String::as_str), Some("radius"));
    assert_eq!(providers_to_check(None).len(), 5);
}

#[tokio::test]
async fn a_missing_file_reads_as_none() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(
        read_auth_text(&[("PI_CODING_AGENT_DIR", dir.path())]).await,
        None
    );
}
