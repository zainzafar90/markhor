use super::*;
use crate::agent_cli::run::Stream;

#[test]
fn only_the_last_32_kib_is_kept() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, &vec![b'a'; MAX_UPDATE_OUTPUT_BYTES]);
    tail.push(Stream::Out, b"\nend");

    let text = tail.text();

    assert!(text.len() <= MAX_UPDATE_OUTPUT_BYTES);
    assert!(text.ends_with("end"));
}

#[test]
fn one_huge_chunk_keeps_its_end() {
    let mut tail = Tail::default();
    let mut chunk = vec![b'x'; MAX_UPDATE_OUTPUT_BYTES * 3];

    chunk.extend_from_slice(b"\nlast words");
    tail.push(Stream::Out, &chunk);

    assert!(tail.text().ends_with("last words"));
    assert!(tail.text().len() <= MAX_UPDATE_OUTPUT_BYTES);
}

#[test]
fn a_secret_looking_value_is_redacted_in_the_tail() {
    let mut tail = Tail::default();

    tail.push(
        Stream::Out,
        b"using token sk-live-0123456789abcdefghij now\n",
    );

    assert!(!tail.text().contains("sk-live"), "{}", tail.text());
}

#[test]
fn a_progress_line_shows_its_final_redraw_only() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, b"10%\r50%\r100% done\n");

    assert_eq!(tail.text(), "100% done");
}

#[test]
fn the_last_line_skips_trailing_blank_lines() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, b"first\nEACCES: permission denied\n\n\n");

    assert_eq!(
        tail.last_line().as_deref(),
        Some("EACCES: permission denied")
    );
}

#[test]
fn a_cut_that_would_strand_a_secret_value_drops_the_whole_line() {
    let mut tail = Tail::default();
    let mut chunk = b"abc password=hunter2 ".to_vec();

    chunk.extend(vec![b'y'; MAX_UPDATE_OUTPUT_BYTES - 9]);
    chunk.push(b'\n');
    tail.push(Stream::Out, &chunk);

    assert!(!tail.text().contains("hunter2"), "{}", tail.text());
}

#[test]
fn a_secret_split_across_chunks_is_still_hidden() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, b"password=hunt");
    tail.push(Stream::Out, b"er2 next\n");

    assert!(!tail.text().contains("hunter2"), "{}", tail.text());
}

#[test]
fn a_coloured_key_is_hidden_after_its_escapes_are_removed() {
    let mut tail = Tail::default();

    tail.push(
        Stream::Out,
        b"key: \x1b[32msk-live-0123456789abcdefghij\x1b[0m ok\n",
    );
    tail.push(
        Stream::Out,
        b"\x1b]0;title\x07\x1b[1;31msk-live-0123456789abcdefghij\n",
    );

    let text = tail.text();

    assert!(!text.contains("sk-live"), "{text}");
    assert!(!text.contains("[32m") && !text.contains("title"), "{text}");
}

#[test]
fn an_oversized_line_never_shows_a_fragment() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, &vec![b'x'; MAX_UPDATE_OUTPUT_BYTES + 1]);
    tail.push(Stream::Out, b" password=hunter2 tail\nnext\n");

    let text = tail.text();

    assert!(
        !text.contains("hunter2") && !text.contains("tail"),
        "{text}"
    );
    assert!(text.ends_with("next"), "{text}");
}

#[test]
fn a_long_progress_meter_is_a_redraw_not_an_oversized_line() {
    let mut tail = Tail::default();

    for _ in 0..20_000 {
        tail.push(Stream::Out, b"##### 50%\r");
    }

    tail.push(Stream::Out, b"100% done\r\nnext\n");

    assert_eq!(tail.text(), "100% done\nnext");
}

#[test]
fn a_secret_split_by_another_streams_line_is_still_hidden() {
    let mut tail = Tail::default();

    tail.push(Stream::Out, b"password=");
    tail.push(Stream::Err, b"progress\n");
    tail.push(Stream::Out, b"hunter2\n");

    assert!(!tail.text().contains("hunter2"), "{}", tail.text());
}
