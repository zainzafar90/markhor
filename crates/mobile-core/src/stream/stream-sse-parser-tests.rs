use super::*;

fn message(id: Option<&str>, event: &str, data: &str) -> SseRecord {
    SseRecord::Message {
        id: id.map(str::to_owned),
        event: event.to_owned(),
        data: data.to_owned(),
    }
}

#[test]
fn splits_records_across_chunks_and_line_endings() {
    let mut parser = SseParser::new();
    let first = parser.feed(": ping\r\nid: 7\r\nevent: run.text\r\ndata: a\r");
    let second = parser.feed("\ndata: b\r\n\r\n");

    assert_eq!(first, [SseRecord::Comment("ping".into())]);
    assert_eq!(second, [message(Some("7"), "run.text", "a\nb")]);
}

#[test]
fn a_record_without_data_is_dropped_and_the_event_defaults_to_message() {
    let mut parser = SseParser::new();
    let records = parser.feed("id: 1\n\ndata: x\n\n");

    assert_eq!(records, [message(None, "message", "x")]);
}

#[test]
fn an_id_with_a_nul_is_ignored() {
    let mut parser = SseParser::new();
    let records = parser.feed("id: a\0b\ndata: x\n\n");

    assert_eq!(records, [message(None, "message", "x")]);
}

#[test]
fn a_multibyte_character_cut_by_a_chunk_edge_survives() {
    let mut parser = SseParser::new();
    let bytes = "data: héllo\n\n".as_bytes();
    let cut = bytes.iter().position(|byte| *byte == 0xC3).unwrap() + 1;
    let first = parser.feed_bytes(&bytes[..cut]);
    let second = parser.feed_bytes(&bytes[cut..]);

    assert!(first.is_empty());
    assert_eq!(second, [message(None, "message", "héllo")]);
}

#[test]
fn a_lone_carriage_return_ends_a_line() {
    let mut parser = SseParser::new();

    assert_eq!(parser.feed("data: a\r\r"), []);
    assert_eq!(
        parser.feed("data: b\n\n"),
        [message(None, "message", "a"), message(None, "message", "b")]
    );
}
