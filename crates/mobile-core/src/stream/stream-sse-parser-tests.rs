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
    let first = parser
        .feed(": ping\r\nid: 7\r\nevent: run.text\r\ndata: a\r")
        .unwrap();
    let second = parser.feed("\ndata: b\r\n\r\n").unwrap();

    assert_eq!(first, [SseRecord::Comment("ping".into())]);
    assert_eq!(second, [message(Some("7"), "run.text", "a\nb")]);
}

#[test]
fn the_servers_retry_frame_yields_no_record() {
    let mut parser = SseParser::new();
    let records = parser.feed("retry: 2000\n\nid: 3\ndata: x\n\n").unwrap();

    assert_eq!(records, [message(Some("3"), "message", "x")]);
}

#[test]
fn a_record_without_data_is_dropped_and_the_event_defaults_to_message() {
    let mut parser = SseParser::new();
    let records = parser.feed("id: 1\n\ndata: x\n\n").unwrap();

    assert_eq!(records, [message(None, "message", "x")]);
}

#[test]
fn an_id_with_a_nul_is_ignored() {
    let mut parser = SseParser::new();
    let records = parser.feed("id: a\0b\ndata: x\n\n").unwrap();

    assert_eq!(records, [message(None, "message", "x")]);
}

#[test]
fn a_multibyte_character_cut_by_a_chunk_edge_survives() {
    let mut parser = SseParser::new();
    let bytes = "data: héllo\n\n".as_bytes();
    let cut = bytes.iter().position(|byte| *byte == 0xC3).unwrap() + 1;
    let first = parser.feed_bytes(&bytes[..cut]).unwrap();
    let second = parser.feed_bytes(&bytes[cut..]).unwrap();

    assert!(first.is_empty());
    assert_eq!(second, [message(None, "message", "héllo")]);
}

#[test]
fn a_lone_carriage_return_ends_a_line() {
    let mut parser = SseParser::new();

    assert_eq!(parser.feed("data: a\r\r").unwrap(), []);
    assert_eq!(
        parser.feed("data: b\n\n").unwrap(),
        [message(None, "message", "a"), message(None, "message", "b")]
    );
}

#[test]
fn a_line_that_never_ends_overflows_at_one_mebibyte() {
    let mut parser = SseParser::new();
    let chunk = "x".repeat(64 * 1024);
    let mut result = Ok(Vec::new());

    for _ in 0..20 {
        result = parser.feed(&chunk);

        if result.is_err() {
            break;
        }
    }

    assert_eq!(result, Err(Overflow));
}

#[test]
fn one_oversized_line_in_a_chunk_overflows() {
    let mut parser = SseParser::new();
    let line = format!("data: {}\n\n", "x".repeat(MAX_LINE_BYTES + 1));

    assert_eq!(parser.feed(&line), Err(Overflow));
}

#[test]
fn many_data_lines_without_a_blank_line_overflow_at_eight_mebibytes() {
    let mut parser = SseParser::new();
    let line = format!("data: {}\n", "x".repeat(MAX_LINE_BYTES - 16));
    let mut result = Ok(Vec::new());

    for _ in 0..10 {
        result = parser.feed(&line);

        if result.is_err() {
            break;
        }
    }

    assert_eq!(result, Err(Overflow));
}

#[test]
fn a_large_event_under_the_caps_is_delivered() {
    let mut parser = SseParser::new();
    let body = "y".repeat(MAX_LINE_BYTES / 2);
    let records = parser.feed(&format!("data: {body}\n\n")).unwrap();

    assert_eq!(records, [message(None, "message", &body)]);
}
