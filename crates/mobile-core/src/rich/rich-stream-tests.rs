use super::*;
use crate::rich::rich_model::{InlineSpan, RichBlock};

const DOC: &str = "# Title\n\nSome **bold** and `code` with [a link](https://markhor.test/x).\n\n- one\n  - nested *two*\n- three\n\n```rust\nfn main() {}\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n> quoted text\n\nlast paragraph here";

fn texts(spans: &[InlineSpan]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

#[test]
fn a_document_parses_into_the_expected_blocks() {
    let blocks = render(DOC, false);
    let kinds: Vec<&str> = blocks
        .iter()
        .map(|block| match block {
            RichBlock::Heading { .. } => "heading",
            RichBlock::Paragraph { .. } => "paragraph",
            RichBlock::List { .. } => "list",
            RichBlock::Code { .. } => "code",
            RichBlock::Table { .. } => "table",
            RichBlock::Quote { .. } => "quote",
            RichBlock::Rule => "rule",
        })
        .collect();

    assert_eq!(
        kinds,
        [
            "heading",
            "paragraph",
            "list",
            "code",
            "table",
            "quote",
            "paragraph"
        ]
    );

    let RichBlock::List { items, ordered, .. } = &blocks[2] else {
        panic!("list");
    };

    assert!(!ordered);
    assert_eq!(items.len(), 2);
    assert!(matches!(items[0].blocks[1], RichBlock::List { .. }));
}

#[test]
fn links_keep_only_safe_schemes_and_html_is_text() {
    let blocks = render(
        "[a](javascript:alert(1)) [b](https://x.test) <b>hi</b> ![i](https://x/i.png)",
        false,
    );
    let RichBlock::Paragraph { spans } = &blocks[0] else {
        panic!("paragraph");
    };
    let links: Vec<_> = spans.iter().filter_map(|span| span.link.clone()).collect();

    assert_eq!(links, ["https://x.test"]);
    assert!(texts(spans).contains("<b>hi</b>"));
}

#[test]
fn code_blocks_carry_their_language() {
    let blocks = render("```rust\nfn x() {}\n```", false);

    assert!(matches!(&blocks[0], RichBlock::Code { language: Some(lang), .. } if lang == "rust"));
}

#[test]
fn streaming_mends_the_hanging_tail() {
    let blocks = render("start **bold and `co", true);
    let RichBlock::Paragraph { spans } = &blocks[0] else {
        panic!("paragraph");
    };

    assert!(spans.iter().any(|span| span.bold));
    assert!(spans.iter().any(|span| span.code));
}

#[test]
fn an_open_code_fence_renders_as_code_while_streaming() {
    let blocks = render("text\n\n```ts\nlet a = 1;\n``", true);

    assert!(matches!(&blocks[1], RichBlock::Code { text, .. } if text.trim() == "let a = 1;"));
}

#[test]
fn the_incremental_reparse_matches_a_full_parse_at_every_prefix() {
    let mut stream = RichStream::default();

    for (end, _) in DOC.char_indices().chain([(DOC.len(), ' ')]) {
        let prefix = &DOC[..end];

        assert_eq!(
            stream.render(prefix, true),
            render(prefix, true),
            "{prefix:?}"
        );
    }
}

#[test]
fn only_the_tail_block_is_reparsed_after_the_first_blocks_settle() {
    let mut stream = RichStream::default();
    let long = format!("{}tail **x", "para\n\n".repeat(2_000));

    let _ = stream.render(&long, true);

    assert!(stream.from > long.len() - 40);

    let started = std::time::Instant::now();

    for n in 0..200 {
        let _ = stream.render(&format!("{long} {n}"), true);
    }

    assert!(started.elapsed().as_millis() < 300);
}

#[test]
fn span_boundaries_stay_exact_while_streaming() {
    let text = "I found the flaky `assertion`. The sync test **reads the clock**, pinned in the fixture and";
    let mut stream = RichStream::default();

    for end in (0..=text.len()).filter(|at| text.is_char_boundary(*at)) {
        let blocks = stream.render(&text[..end], true);
        let Some(RichBlock::Paragraph { spans }) = blocks.first() else {
            continue;
        };

        for span in spans.iter().filter(|span| span.code) {
            assert_eq!(span.text.trim(), span.text, "{:?}", &text[..end]);
        }
    }

    let done = stream.render(text, true);
    let RichBlock::Paragraph { spans } = &done[0] else {
        panic!("paragraph");
    };

    assert!(
        spans
            .iter()
            .any(|span| span.code && span.text == "assertion")
    );
    assert!(
        spans
            .iter()
            .any(|span| span.bold && span.text == "reads the clock")
    );
}

#[test]
fn a_multibyte_char_at_the_guard_edge_does_not_force_reparsing() {
    let text = format!("\u{1F600}{}\n\nmore text", "a".repeat(61));
    let mut stream = RichStream::default();

    let _ = stream.render(&text, true);
    let settled = stream.from;

    let _ = stream.render(&format!("{text} and more"), true);

    assert!(settled > 0);
    assert!(stream.from >= settled);
}

#[test]
fn the_tail_is_parsed_once_per_update() {
    let mut stream = RichStream::default();
    let long = format!("{}tail", "para\n\n".repeat(500));
    let _ = stream.render(&long, true);
    let blocks = stream.render(&format!("{long} **x"), true);

    assert_eq!(blocks.len(), 501);
}

#[test]
fn a_single_line_break_stays_a_newline() {
    let blocks = render("rename the field\nupdate the tests", false);
    let RichBlock::Paragraph { spans } = &blocks[0] else {
        panic!("paragraph");
    };

    assert_eq!(texts(spans), "rename the field\nupdate the tests");
}

#[test]
fn a_lost_body_restarts_from_a_full_render() {
    let mut stream = RichStream::default();
    let long = format!("{}tail", "para\n\n".repeat(20));

    let _ = stream.render_onto(&long, true, Vec::new());

    let again = stream.render_onto(&format!("{long} x"), true, Vec::new());

    assert_eq!(again, render(&format!("{long} x"), true));
}
