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
