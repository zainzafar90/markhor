use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;

use crate::normalize::Normalizer;
use crate::wire::parse_frame;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

/* hand-made in the shape the CLI streams for an image Read */
fn image_part(data: &str) -> String {
    format!(
        r#"{{"type":"image","source":{{"type":"base64","media_type":"image/png","data":"{data}"}}}}"#
    )
}

fn result_events(content: &str) -> Vec<AdapterEvent> {
    let mut normalizer = Normalizer::new(&NativeSessionId(SESSION.into()));
    let line = format!(
        r#"{{"type":"user","message":{{"content":[{{"type":"tool_result","tool_use_id":"t1","content":{content}}}]}}}}"#
    );

    normalizer.frame(parse_frame(&line).unwrap(), false).events
}

fn kept_images(events: &[AdapterEvent]) -> usize {
    match events.first() {
        Some(AdapterEvent::ToolImages { images, .. }) => images.len(),
        _ => 0,
    }
}

fn text_result(events: &[AdapterEvent]) -> &AdapterEvent {
    let last = events.last().unwrap();

    assert!(matches!(last, AdapterEvent::ToolResult { .. }));

    last
}

#[test]
fn one_image_comes_before_its_result() {
    let events = result_events(&format!("[{}]", image_part("aGk=")));

    assert_eq!(events.len(), 2);

    let AdapterEvent::ToolImages { tool_id, images } = &events[0] else {
        panic!("expected images first, got {:?}", events[0]);
    };

    assert_eq!(tool_id, "t1");
    assert_eq!(images[0].media_type, "image/png");
    assert_eq!(images[0].data, b"hi");
    assert!(matches!(&events[1], AdapterEvent::ToolResult { output, .. } if output.is_empty()));
}

#[test]
fn nine_images_keep_the_first_four() {
    let parts = vec![image_part("aGk="); 9].join(",");
    let events = result_events(&format!("[{parts}]"));

    assert_eq!(kept_images(&events), 4);
}

#[test]
fn bad_base64_is_dropped_and_text_is_kept() {
    let parts = format!(
        r#"[{{"type":"text","text":"seen"}},{}]"#,
        image_part("not base64!")
    );
    let events = result_events(&parts);

    assert_eq!(kept_images(&events), 0);
    assert!(
        matches!(text_result(&events), AdapterEvent::ToolResult { output, .. } if output == "seen")
    );
}

#[test]
fn a_non_image_payload_is_not_an_image_part() {
    let events = result_events(
        r#"[{"type":"document","source":{"type":"base64","media_type":"application/pdf","data":"aGk="}},{"type":"image","source":{"type":"url","url":"http://x"}}]"#,
    );

    assert_eq!(events.len(), 1);
    assert_eq!(kept_images(&events), 0);
}

#[test]
fn a_string_only_result_has_no_images() {
    let events = result_events(r#""plain text""#);

    assert_eq!(events.len(), 1);
    assert!(
        matches!(&events[0], AdapterEvent::ToolResult { output, .. } if output == "plain text")
    );
}
