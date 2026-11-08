use super::*;

fn shown(source: &str) -> String {
    visible_text(source).into_owned()
}

#[test]
fn plain_text_is_borrowed_untouched() {
    assert!(matches!(visible_text("a **b** `c`"), Cow::Borrowed(_)));
}

#[test]
fn link_targets_and_titles_are_dropped_but_labels_stay() {
    assert_eq!(
        shown("see [docs](https://x.dev/a_(b) \"Title\") now"),
        "see [docs] now"
    );
    assert_eq!(shown("[a](<u r l>) and [b]( c )"), "[a] and [b]");
    assert_eq!(shown("[a](broken and ](ok)"), "[a](broken and ]");
}

#[test]
fn images_vanish_with_their_alt_text() {
    assert_eq!(shown("x ![chart [1]](a.png) y"), "x  y");
}

#[test]
fn fence_languages_are_dropped_but_code_stays() {
    assert_eq!(
        shown("```rust\nlet x = [1](2);\n```\nafter"),
        "```\nlet x = [1](2);\n```\nafter"
    );
    assert_eq!(shown("~~~ python\nx\n~~~\n"), "~~~\nx\n~~~\n");
}

#[test]
fn a_closing_fence_ends_the_block() {
    assert_eq!(shown("```a\n```\n[l](u)"), "```\n```\n[l]");
}

#[test]
fn definitions_vanish_and_footnotes_stay() {
    assert_eq!(shown("[id]: https://x.dev\ntext"), "text");
    assert_eq!(shown("[^1]: note body"), "[^1]: note body");
}

#[test]
fn a_defined_reference_id_is_dropped_but_the_label_stays() {
    assert_eq!(
        shown("see [docs][Ref] and [x][nope]\n\n[ref]: https://x.dev\n"),
        "see [docs] and [x][nope]\n\n"
    );
    assert_eq!(shown("[a][ref] [b][]\n[REF]: u"), "[a] [b][]\n");
}

#[test]
fn reference_ids_inside_fences_stay() {
    assert_eq!(
        shown("```\n[a][ref]\n```\n[ref]: u\n"),
        "```\n[a][ref]\n```\n"
    );
}

#[test]
fn a_code_span_can_open_on_one_line_and_close_on_the_next() {
    assert_eq!(
        shown("a `[x][ref]\nstill` [y][ref]\n[ref]: u\n"),
        "a `[x][ref]\nstill` [y]\n"
    );
    assert_eq!(
        shown("a ` [x][ref]\n\n[y][ref]\n[ref]: u"),
        "a ` [x]\n\n[y]\n"
    );
}

#[test]
fn reference_syntax_in_code_spans_and_escapes_stays_text() {
    assert_eq!(
        shown("`[x][ref]` and [y][ref]\n[ref]: u\n"),
        "`[x][ref]` and [y]\n"
    );
    assert_eq!(
        shown("``a ` [x][ref]`` [z][ref]\n[ref]: u"),
        "``a ` [x][ref]`` [z]\n"
    );
    assert_eq!(
        shown("\\[x\\][ref] [x]\\[ref]\n[ref]: u"),
        "\\[x\\][ref] [x]\\[ref]\n"
    );
}
