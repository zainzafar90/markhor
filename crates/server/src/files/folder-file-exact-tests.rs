use markhor_contract::folder_files::{LineEnding, ReadOnlyReason};

use super::*;

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

fn classified(bytes: &[u8]) -> Classified {
    classify(bytes)
}

#[test]
fn the_hash_is_sha256_of_the_raw_bytes_as_lowercase_hex() {
    assert_eq!(
        classified(b"abc").exact.hash,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn a_bom_is_reported_and_left_out_of_the_text() {
    let found = classified(&[BOM, b"hi\n"].concat());

    assert!(found.exact.bom);
    assert_eq!(found.text, "hi\n");
    assert_eq!(found.reason, None);
}

#[test]
fn crlf_text_reaches_the_editor_with_plain_newlines() {
    let found = classified(b"a\r\nb\r\n");

    assert_eq!(found.exact.line_ending, LineEnding::Crlf);
    assert_eq!(found.text, "a\nb\n");
    assert_eq!(found.reason, None);
}

#[test]
fn lf_text_and_text_without_a_break_are_told_apart() {
    assert_eq!(classified(b"a\nb\n").exact.line_ending, LineEnding::Lf);
    assert_eq!(classified(b"a").exact.line_ending, LineEnding::None);
    assert_eq!(classified(b"").exact.line_ending, LineEnding::None);
}

#[test]
fn mixed_and_lone_cr_endings_are_read_only_and_shown_untouched() {
    for bytes in [&b"a\r\nb\n"[..], b"a\rb", b"a\r\nb\rc"] {
        let found = classified(bytes);

        assert_eq!(found.exact.line_ending, LineEnding::Mixed, "{bytes:?}");
        assert_eq!(found.reason, Some(ReadOnlyReason::MixedLineEndings));
        assert_eq!(found.text.as_bytes(), bytes);
    }
}

#[test]
fn invalid_utf8_is_read_only() {
    let found = classified(b"ok \xff\xfe bad");

    assert_eq!(found.reason, Some(ReadOnlyReason::InvalidUtf8));
}

#[test]
fn a_nul_byte_is_binary_and_wins_over_bad_utf8() {
    assert_eq!(classified(b"a\0\xff").reason, Some(ReadOnlyReason::Binary));
}

#[test]
fn saving_keeps_a_bom_and_crlf_so_one_changed_line_round_trips_byte_for_byte() {
    let disk = [BOM, b"one\r\ntwo\r\nthree\r\n"].concat();
    let found = classified(&disk);
    let edited = found.text.replace("two", "2");
    let written = encode(&edited, &found.exact);

    assert_eq!(written, [BOM, b"one\r\n2\r\nthree\r\n"].concat());
    assert_eq!(encode(&found.text, &found.exact), disk);
}

#[test]
fn saving_never_adds_a_bom_or_carriage_returns_to_a_plain_file() {
    let found = classified(b"a\nb\n");

    assert_eq!(encode("a\nc\n", &found.exact), b"a\nc\n");
}

#[test]
fn saving_into_a_crlf_file_does_not_double_carriage_returns() {
    let found = classified(b"a\r\n");

    assert_eq!(encode("a\r\nb\n", &found.exact), b"a\r\nb\r\n");
}

#[test]
fn the_saved_bytes_hash_to_what_the_next_read_reports() {
    let found = classified(&[BOM, b"x\r\n"].concat());
    let written = encode("x\ny\n", &found.exact);

    assert_eq!(hash_hex(&written), classified(&written).exact.hash);
}
