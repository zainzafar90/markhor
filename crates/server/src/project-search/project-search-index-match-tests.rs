use super::*;

fn request(text: &str) -> SearchRequest {
    SearchRequest {
        text: text.to_owned(),
        case_sensitive: false,
        whole_word: false,
        regex: false,
        within: None,
    }
}

fn found(request: &SearchRequest, text: &str, max: usize) -> Vec<(u32, usize, String)> {
    let matcher = Matcher::new(request).unwrap();
    let mut cache = matcher.cache();
    let mut out = Vec::new();

    matcher.lines(
        &mut cache,
        text.as_bytes(),
        max,
        &mut |line, column, bytes| {
            out.push((line, column, String::from_utf8_lossy(bytes).into_owned()));
        },
    );

    out
}

fn numbers(hits: &[(u32, usize, String)]) -> Vec<u32> {
    hits.iter().map(|hit| hit.0).collect()
}

#[test]
fn plain_text_is_literal_so_regex_symbols_do_not_act() {
    let hits = found(&request("a.c(1)"), "abc(1)\na.c(1)\n", 10);

    assert_eq!(hits, [(2, 1, "a.c(1)".to_owned())]);
}

#[test]
fn the_default_ignores_case_and_the_case_toggle_does_not() {
    let mut exact = request("Foo");

    assert_eq!(found(&request("Foo"), "foo\nFOO\n", 10).len(), 2);

    exact.case_sensitive = true;

    assert_eq!(
        found(&exact, "foo\nFOO\nFoo\n", 10),
        [(3, 1, "Foo".to_owned())]
    );
}

#[test]
fn whole_word_needs_a_non_word_edge_on_both_sides() {
    let mut word = request("cat");

    word.whole_word = true;

    let hits = found(&word, "concat\ncat food\nthe-cat.\ncats\n", 10);

    assert_eq!(numbers(&hits), [2, 3]);
}

#[test]
fn whole_word_with_a_symbol_start_follows_git_and_checks_the_neighbours_only() {
    let mut word = request("-rf");

    word.whole_word = true;

    let hits = found(&word, "rm -rf x\nrm a-rf\n-rf\n", 10);

    assert_eq!(numbers(&hits), [1, 3]);
}

#[test]
fn a_regex_matches_per_line_and_never_across_a_newline() {
    let mut pattern = request(r"a\s+b");

    pattern.regex = true;

    let hits = found(&pattern, "a\nb\na  b\n", 10);

    assert_eq!(hits, [(3, 1, "a  b".to_owned())]);
}

#[test]
fn columns_are_one_based_byte_offsets_of_the_first_match() {
    let hits = found(&request("é"), "ab é é\n", 10);

    assert_eq!(hits, [(1, 4, "ab é é".to_owned())]);
}

#[test]
fn lines_are_numbered_from_one_and_the_last_line_needs_no_newline() {
    let hits = found(&request("x"), "a\n\nx\nb\nx", 10);

    assert_eq!(numbers(&hits), [3, 5]);
}

#[test]
fn the_per_file_cap_stops_the_scan_of_that_file() {
    let text = "x\n".repeat(50);

    assert_eq!(found(&request("x"), &text, 7).len(), 7);
}

#[test]
fn an_empty_match_regex_reports_each_real_line_once() {
    let mut empty = request("z*");

    empty.regex = true;

    assert_eq!(found(&empty, "a\nb\n", 10).len(), 2);
}

#[test]
fn a_bad_regex_is_refused_with_its_reason() {
    let mut bad = request("(");

    bad.regex = true;

    let error = Matcher::new(&bad).err().unwrap();

    assert!(error.to_string().contains("invalid regular expression"));
}

#[test]
fn invalid_utf8_in_a_file_still_matches_the_valid_lines() {
    let matcher = Matcher::new(&request("ok")).unwrap();
    let mut cache = matcher.cache();
    let mut count = 0;

    matcher.lines(
        &mut cache,
        b"\xff\xfe junk\nok line\n",
        10,
        &mut |_, _, _| {
            count += 1;
        },
    );

    assert_eq!(count, 1);
}

#[test]
fn is_match_agrees_with_lines_for_a_plain_query() {
    let matcher = Matcher::new(&request("needle")).unwrap();
    let mut cache = matcher.cache();

    assert!(matcher.is_match(&mut cache, b"hay NEEDLE hay"));
    assert!(!matcher.is_match(&mut cache, b"hay only"));
}
