use super::*;

fn mends(input: &str, expected: &str) {
    assert_eq!(close_inline(input).as_deref(), Some(expected), "{input:?}");
}

fn stays(input: &str) {
    assert_eq!(close_inline(input), None, "{input:?}");
}

#[test]
fn balanced_text_needs_nothing() {
    for text in [
        "plain words",
        "a **b** and *c* and `d` and ~~e~~",
        "[docs](https://x.dev) done",
        "",
    ] {
        stays(text);
    }
}

#[test]
fn bold_italic_and_strike_close_nested_innermost_first() {
    mends("**bold", "**bold**");
    mends("some *em", "some *em*");
    mends("a __b", "a __b__");
    mends("***both", "***both***");
    mends("~~gone", "~~gone~~");
    mends("**a *b", "**a *b***");
    mends("_a **b", "_a **b**_");
}

#[test]
fn half_streamed_closers_complete() {
    mends("**bold*", "**bold**");
    mends("__b_", "__b__");
    mends("~~gone~", "~~gone~~");
}

#[test]
fn bare_openers_intraword_marks_escapes_and_list_markers_stay_literal() {
    for text in [
        "**",
        "text **",
        "*",
        "~~",
        "`",
        "2*3 equals 6",
        "snake_case_name",
        "20~25 degrees",
    ] {
        stays(text);
    }

    for text in [
        r"\*not emphasis",
        r"a \** b",
        "* item one",
        "- a\n* b",
        "~x~y",
    ] {
        stays(text);
    }
}

#[test]
fn closers_go_before_trailing_whitespace() {
    mends("**bold ", "**bold** ");
    mends("*em\n", "*em*\n");
}

#[test]
fn inline_code_closes_and_shields_marks_inside_it() {
    mends("`code", "`code`");
    mends("call `a ** b", "call `a ** b`");
    mends("``a`", "``a```");
    stays("`done` after");
}

#[test]
fn a_link_shows_its_text_and_the_partial_url_never_shows() {
    mends("[docs](https://x.dev/lo", "[docs]()");
    mends("see [do", "see [do]()");
    mends("![alt](https://x/i.p", "![alt]()");
    mends("[**a", "[**a**]()");
    mends("**a [b", "**a [b]()**");
    mends("**see [a](http", "**see [a]()**");
    mends("[a](https://x.dev/(y", "[a]()");

    for text in [
        "see [",
        "[x] task-like",
        "[a](https://x.dev/(y)) done",
        "[**a] done",
        "- [x",
        "- [ ",
    ] {
        stays(text);
    }
}

#[test]
fn a_setext_underline_in_progress_stays_a_paragraph() {
    assert_eq!(
        mend_tail("para\n-", Leaf::Heading).as_deref(),
        Some("para\n-\u{200b}")
    );
    assert_eq!(
        mend_tail("**b\n=", Leaf::Heading).as_deref(),
        Some("**b**\n=\u{200b}")
    );
    assert_eq!(mend_tail("para\n---", Leaf::Heading), None);
}

#[test]
fn a_partial_delimiter_row_shows_the_table_it_becomes() {
    assert_eq!(
        mend_tail("| a | b |\n|-", Leaf::Paragraph).as_deref(),
        Some("| a | b |\n| --- | --- |")
    );
    assert_eq!(mend_tail("a | b\n-", Leaf::Paragraph), None);
}

#[test]
fn a_half_typed_opening_fence_is_hidden_until_it_opens() {
    assert_eq!(
        mend_tail("text\n``", Leaf::Paragraph).as_deref(),
        Some("text")
    );
    assert_eq!(mend_tail("``", Leaf::Paragraph).as_deref(), Some(""));
}

#[test]
fn a_half_typed_closing_fence_is_dropped_from_the_code() {
    assert_eq!(
        mend_tail("```ts\nfoo\n``", Leaf::Code).as_deref(),
        Some("```ts\nfoo")
    );
    assert_eq!(
        mend_tail("````\nfoo\n```", Leaf::Code).as_deref(),
        Some("````\nfoo")
    );
    assert_eq!(mend_tail("```ts\nfoo\n```", Leaf::Code), None);
    assert_eq!(mend_tail("    indented\n``", Leaf::Code), None);
    assert_eq!(mend_tail("| a |", Leaf::Other), None);
}

#[test]
fn a_long_unbalanced_run_stays_fast() {
    let text = format!("{}x", "[(".repeat(20_000));
    let started = std::time::Instant::now();

    let _ = close_inline(&text);

    assert!(started.elapsed().as_millis() < 1_500);
}

#[test]
fn a_closing_fence_inside_a_quote_or_list_is_dropped_like_the_web_does() {
    assert_eq!(
        mend_tail("> ```ts\n> foo\n> ``", Leaf::Code).as_deref(),
        Some("> ```ts\n> foo")
    );
    assert_eq!(
        mend_tail("- ```\n  foo\n  ``", Leaf::Code).as_deref(),
        Some("- ```\n  foo")
    );
    assert_eq!(
        mend_tail("> text\n> ``", Leaf::Paragraph).as_deref(),
        Some("> text")
    );
}

#[test]
fn supplementary_letters_are_not_word_characters_as_in_the_web() {
    /* cross-checked against the web closeInline on the same inputs */
    mends("\u{10400}_\u{10400}", "\u{10400}_\u{10400}_");
    stays("a_b");
    mends("x \u{10400}*y", "x \u{10400}*y*");
}
