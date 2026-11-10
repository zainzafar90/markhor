use crate::rich::rich_model::RichBlock;
use crate::rich::rich_stream::render;

fn spans(source: &str) -> Vec<(String, bool, bool)> {
    match &render(source, false)[0] {
        RichBlock::Paragraph { spans } => spans
            .iter()
            .map(|s| (s.text.clone(), s.code, s.italic))
            .collect(),
        other => panic!("not a paragraph: {other:?}"),
    }
}

#[test]
fn double_dollar_math_is_monospace_source_not_emphasis() {
    let got = spans("see $$a_b * c_d$$ done");

    assert!(got.contains(&("a_b * c_d".to_owned(), true, false)));
}

#[test]
fn single_dollar_math_stays_literal_text() {
    let got = spans("cost $a_b * c_d$ ok");

    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, "cost $a_b * c_d$ ok");
    assert!(!got[0].2);
}

#[test]
fn prices_are_untouched() {
    assert_eq!(spans("pay $5 or $10")[0].0, "pay $5 or $10");
}

#[test]
fn math_and_mermaid_fences_keep_their_language() {
    for lang in ["math", "mermaid"] {
        let blocks = render(&format!("```{lang}\nx\n```"), false);

        assert!(matches!(&blocks[0], RichBlock::Code { language: Some(l), .. } if l == lang));
    }
}

fn streamed_text(source: &str) -> String {
    match &render(source, true)[0] {
        RichBlock::Paragraph { spans } => spans.iter().map(|s| s.text.as_str()).collect(),
        other => panic!("not a paragraph: {other:?}"),
    }
}

#[test]
fn streaming_display_math_gains_no_closers() {
    assert_eq!(streamed_text("$$x_{i}$$"), "x_{i}");
    assert_eq!(streamed_text("$$a * b_c `d$$"), "a * b_c `d");
}

#[test]
fn streaming_inline_math_gains_no_closers() {
    assert_eq!(streamed_text("see $x_{i}$"), "see $x_{i}$");
    assert_eq!(streamed_text("see $a * b `c$ ok"), "see $a * b `c$ ok");
}

#[test]
fn streaming_unclosed_math_gains_no_closers() {
    assert_eq!(streamed_text("$$x_{i"), "$$x_{i");
    assert_eq!(streamed_text("say $a * b_"), "say $a * b_");
    assert_eq!(streamed_text("$$a `b"), "$$a `b");
}

#[test]
fn streaming_still_mends_text_after_math() {
    assert_eq!(streamed_text("$$x_i$$ and *bold"), "x_i and bold");
}
