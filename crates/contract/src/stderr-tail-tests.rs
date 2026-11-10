use super::*;

#[tokio::test]
async fn invalid_utf8_never_stops_the_drain() {
    let bytes: &[u8] = b"first \xff\xfe line\nsecond line\n";
    let tail = StderrTail::default();

    drain_stderr(bytes, tail.clone(), "test").await;

    assert_eq!(
        tail.text().as_deref(),
        Some("first \u{fffd}\u{fffd} line\nsecond line")
    );
}

#[tokio::test]
async fn a_huge_line_keeps_its_head_and_the_next_line_survives() {
    let mut bytes = vec![b'x'; 2 * 1024 * 1024];

    bytes.extend_from_slice(b"\nafter\n");

    let tail = StderrTail::default();

    drain_stderr(&bytes[..], tail.clone(), "test").await;

    let text = tail.text().unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], format!("{}…", "x".repeat(KEEP_LINE_CHARS)));
    assert_eq!(lines[1], "after");
}

#[test]
fn only_a_cut_line_ends_with_the_clip_mark() {
    let tail = StderrTail::default();
    let full = "y".repeat(KEEP_LINE_CHARS);

    tail.push(&format!("{full}z"));
    tail.push(&full);

    assert_eq!(tail.text(), Some(format!("{full}…\n{full}")));
}

#[test]
fn the_tail_keeps_only_the_last_lines() {
    let tail = StderrTail::default();

    for index in 0..20 {
        tail.push(&format!("line {index}"));
    }

    let text = tail.text().unwrap_or_default();

    assert_eq!(text.lines().count(), KEEP_LINES);
    assert!(text.starts_with("line 8"));
    assert_eq!(
        tail.explain("boom"),
        format!("boom\n\nagent stderr:\n{text}")
    );
    assert_eq!(StderrTail::default().explain("boom"), "boom");
}

#[tokio::test]
async fn a_line_cut_by_the_reader_keeps_its_mark_through_redaction() {
    let line = format!("key={} PrivateEnvValueabcdefg\nafter\n", "x".repeat(4070));
    let tail = StderrTail::default();

    drain_stderr(line.as_bytes(), tail.clone(), "test").await;

    assert_eq!(
        tail.text().as_deref(),
        Some("key=[redacted] PrivateEnvValueabcdef…\nafter")
    );
}

#[tokio::test]
async fn a_reader_cut_inside_a_character_leaves_no_replacement_mark() {
    let line = format!("key={} abcdeféghi\nafter\n", "x".repeat(4084));
    let tail = StderrTail::default();

    drain_stderr(line.as_bytes(), tail.clone(), "test").await;

    assert_eq!(
        tail.text().as_deref(),
        Some("key=[redacted] abcdef…\nafter")
    );
}
