use super::*;

fn record(path: &str, line: u32) -> Record {
    Record {
        path: path.to_owned(),
        line,
        column: 1,
        text: format!("line {line}").into_bytes(),
    }
}

#[test]
fn a_record_splits_into_path_line_column_and_text() {
    let parsed = parse_record(b"src/a.rs\x0012\x005\x00let x = a:b;").unwrap();

    assert_eq!(parsed.path, "src/a.rs");
    assert_eq!((parsed.line, parsed.column), (12, 5));
    assert_eq!(parsed.text, b"let x = a:b;");
}

#[test]
fn a_path_with_a_colon_or_space_survives_because_git_separates_with_nul() {
    let parsed = parse_record(b"we ird:name.txt\x001\x007\x00hello").unwrap();

    assert_eq!(parsed.path, "we ird:name.txt");
}

#[test]
fn lines_that_are_not_records_are_skipped() {
    for raw in [
        &b"no-nul-here"[..],
        b"a\x00x\x001\x00t",
        b"a\x001\x00t",
        b"\xff\x001\x001\x00t",
    ] {
        assert!(parse_record(raw).is_none(), "{raw:?}");
    }
}

#[test]
fn a_short_line_is_trimmed_of_indent_and_carriage_return() {
    assert_eq!(display_text(b"    return x;\r", 5), "return x;");
}

#[test]
fn a_long_line_is_cut_around_the_match_with_ellipses() {
    let mut raw = vec![b'a'; 1000];

    raw.extend_from_slice(b"NEEDLE");
    raw.extend(vec![b'b'; 1000]);

    let shown = display_text(&raw, 1001);

    assert!(shown.starts_with('…') && shown.ends_with('…'));
    assert!(shown.contains("NEEDLE"));
    assert_eq!(shown.chars().count(), LINE_CHARS + 2);
}

#[test]
fn a_match_near_the_end_keeps_a_full_window() {
    let mut raw = vec![b'a'; 500];

    raw.extend_from_slice(b"END");

    let shown = display_text(&raw, 501);

    assert!(shown.ends_with("END"));
    assert_eq!(shown.chars().count(), LINE_CHARS + 1);
}

#[test]
fn invalid_utf8_and_multibyte_text_never_split_a_character() {
    let mut raw = "héllo wörld ".repeat(40).into_bytes();

    raw.push(0xff);

    let shown = display_text(&raw, 14);

    assert!(shown.contains('\u{fffd}') || shown.contains('…'));
    assert!(shown.chars().count() <= LINE_CHARS + 2);
}

#[test]
fn a_file_lists_twenty_matches_then_counts_the_rest() {
    let mut collector = Collector::default();

    for line in 1..=32 {
        assert_eq!(collector.accept(record("a.rs", line)), Flow::Continue);
    }

    let (files, capped) = collector.finish();

    assert!(!capped);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].hits.len(), PER_FILE);
    assert_eq!(files[0].more, 12);
}

#[test]
fn a_file_that_reaches_git_s_per_file_count_says_its_rest_is_at_least_that() {
    let mut capped_file = Collector::default();
    let mut exact_file = Collector::default();

    for line in 1..=MAX_COUNT as u32 {
        capped_file.accept(record("a.rs", line));
    }

    for line in 1..MAX_COUNT as u32 {
        exact_file.accept(record("b.rs", line));
    }

    let (files, _) = capped_file.finish();

    assert_eq!(files[0].more as usize, MAX_COUNT - PER_FILE);
    assert!(files[0].more_capped);
    assert!(!exact_file.finish().0[0].more_capped);
}

#[test]
fn the_five_hundred_first_listed_match_stops_the_search() {
    let mut collector = Collector::default();

    for file in 0..25 {
        for line in 1..=20 {
            assert_eq!(
                collector.accept(record(&format!("f{file}.rs"), line)),
                Flow::Continue
            );
        }
    }

    assert_eq!(collector.accept(record("f25.rs", 1)), Flow::Stop);

    let (files, capped) = collector.finish();
    let listed: usize = files.iter().map(|file| file.hits.len()).sum();

    assert!(capped);
    assert_eq!(listed, MAX_SHOWN);
    assert_eq!(files.len(), 25);
}

#[test]
fn matches_hidden_by_the_per_file_cap_do_not_count_toward_the_total() {
    let mut collector = Collector::default();

    for line in 1..=600 {
        collector.accept(record("big.rs", line));
    }

    let (files, capped) = collector.finish();

    assert!(!capped);
    assert_eq!(files[0].more, 580);
}

#[test]
fn the_reply_size_cap_stops_before_the_matches_cap() {
    let mut collector = Collector::default();
    let wide = |file: usize| Record {
        path: format!("f{file}.rs"),
        line: 1,
        column: 1,
        text: "😀".repeat(1000).into_bytes(),
    };
    let mut stopped = false;

    for file in 0..500 {
        if collector.accept(wide(file)) == Flow::Stop {
            stopped = true;
            break;
        }
    }

    let (files, capped) = collector.finish();

    assert!(stopped && capped);
    assert!(files.len() < 300);
}
