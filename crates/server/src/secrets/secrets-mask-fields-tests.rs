use serde_json::json;

use super::{agent_secrets, mask_clipped, mask_json_text, with_json_forms};
use crate::secrets::mask_stream::SecretMask;

#[test]
fn json_forms_add_an_escaped_copy_only_when_it_differs() {
    let forms = with_json_forms(&["plain".to_owned(), "a\"b\nc".to_owned()]);

    assert_eq!(forms, ["plain", "a\"b\nc", "a\\\"b\\nc"]);
}

#[test]
fn untouched_json_keeps_its_original_text() {
    let mask = SecretMask::new(&["s3cret".to_owned()], 1);
    let text = r#"{"z": 1, "a": [2, "x"]}"#;

    assert_eq!(mask_json_text(&mask, text), text);
    assert_eq!(mask_json_text(&mask, "not json s3cret"), "not json ***");
}

#[test]
fn nested_keys_and_values_are_masked_after_decoding() {
    let secret = "q\\w\te";
    let mask = SecretMask::new(&[secret.to_owned()], 1);
    let text = json!({ "a": [{ secret: format!("x{secret}") }] }).to_string();
    let out: serde_json::Value = serde_json::from_str(&mask_json_text(&mask, &text)).unwrap();

    assert_eq!(out, json!({ "a": [{ "***": "x***" }] }));
}

#[test]
fn a_secret_with_control_characters_is_masked_once_stripped() {
    let mask = agent_secrets(&["ab\tcd\r".to_owned()]);

    assert_eq!(mask.whole("x abcd y"), "x *** y");
}

#[test]
fn a_cut_mark_masks_the_secret_start_before_it() {
    let mask = SecretMask::new(&["s3cret".to_owned()], 1);
    let mut cut = "echo s3c\n… [truncated]".to_owned();

    mask_clipped(&mask, &mut cut);

    assert_eq!(cut, "echo ***\n… [truncated]");
}

#[test]
fn a_cut_stderr_line_inside_the_text_hides_its_secret_start() {
    let mask = SecretMask::new(&["s3cret".to_owned()], 1);
    let mut ended = "exited 1\n\nagent stderr:\nkey=s3c…\nkey=s3cret\nlast s3…".to_owned();

    mask_clipped(&mask, &mut ended);

    assert_eq!(
        ended,
        "exited 1\n\nagent stderr:\nkey=***…\nkey=***\nlast ***…"
    );
}

#[test]
fn a_shorter_overlapping_secret_never_shows_the_longer_tail_at_a_cut() {
    let mask = SecretMask::new(&["abcdef".to_owned(), "abcdefghi".to_owned()], 1);
    let mut ended = "key=abcdefg…".to_owned();
    let mut inner = "key=abcdefg…\nnext abcdef ok abcdefghi".to_owned();

    mask_clipped(&mask, &mut ended);
    mask_clipped(&mask, &mut inner);

    assert_eq!(ended, "key=***…");
    assert_eq!(inner, "key=***…\nnext *** ok ***");
}

#[test]
fn many_inner_cuts_mask_in_linear_time() {
    let mask = SecretMask::new(&["s3cret".to_owned()], 1);
    let mut text = "…\n".repeat(64 * 1024 / 4);
    let started = std::time::Instant::now();

    mask_clipped(&mask, &mut text);

    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(text.len(), 64 * 1024);
}

#[test]
fn secrets_overlapping_at_other_offsets_merge_into_one_mask() {
    let mask = SecretMask::new(&["abcdef".to_owned(), "defghijkl".to_owned()], 1);
    let mut cut = "abcdefgh\n[output cut]".to_owned();

    mask_clipped(&mask, &mut cut);

    assert_eq!(cut, "***\n[output cut]");
}

#[test]
fn clipped_json_escaped_twice_hides_the_secret_start() {
    let mask = agent_secrets(&["a\"bcdef".to_owned()]);
    let text = "{\"command\":\"run a\\\\\\\"bc\n[output cut]";

    assert_eq!(
        mask_json_text(&mask, text),
        "{\"command\":\"run ***\n[output cut]"
    );
}

#[test]
fn a_secret_containing_a_clip_mark_is_masked_whole() {
    let mask = agent_secrets(&["alpha…\nprivateToken987".to_owned()]);
    let mut text = "alpha…\nprivateToken987".to_owned();

    mask_clipped(&mask, &mut text);

    assert_eq!(text, "***");
}
