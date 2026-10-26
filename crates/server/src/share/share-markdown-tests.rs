use super::*;

fn user(text: &str) -> ShareItem {
    ShareItem::User {
        time: Some("2026-10-26 09:14".to_owned()),
        text: text.to_owned(),
        starred: false,
        attachments: Vec::new(),
    }
}

fn agent() -> ShareItem {
    ShareItem::Agent {
        agent: "Codex".to_owned(),
        model: "gpt-6".to_owned(),
    }
}

fn reply(text: &str) -> ShareItem {
    ShareItem::Reply {
        text: text.to_owned(),
    }
}

fn tool(line: &str, output: Option<&str>) -> ShareItem {
    ShareItem::Tool {
        line: line.to_owned(),
        output: output.map(str::to_owned),
    }
}

#[test]
fn a_chat_reads_as_a_titled_outline_of_turns() {
    let items = [
        user("why is it flaky\n\nsee the log"),
        agent(),
        tool("Ran `cargo test` · exit 1", None),
        tool("Read src/queue.rs", None),
        reply("The drain **races** the clock."),
    ];
    let expected = "# Fix the queue\n\n\
        ## You · 2026-10-26 09:14\n\n\
        > why is it flaky\n>\n> see the log\n\n\
        **Codex · gpt-6**\n\n\
        - Ran `cargo test` · exit 1\n- Read src/queue.rs\n\n\
        The drain **races** the clock.\n";

    assert_eq!(render_markdown("Fix the queue", &items), expected);
}

#[test]
fn the_same_items_give_the_same_bytes() {
    let items = [user("a"), agent(), reply("b")];

    assert_eq!(
        render_markdown("T", &items),
        render_markdown("T", &items.clone())
    );
}

#[test]
fn a_user_heading_or_fence_stays_inside_its_quote() {
    let text = render_markdown("T", &[user("# not a heading\n```\nopen")]);

    assert!(text.contains("> # not a heading\n> ```\n> open\n"));
}

#[test]
fn an_unclosed_fence_in_a_reply_cannot_swallow_the_next_turn() {
    let items = [
        user("a"),
        agent(),
        reply("text\n```rust\nlet x = 1;"),
        user("b"),
    ];
    let text = render_markdown("T", &items);

    assert!(text.contains("let x = 1;\n```\n\n## You"));
}

#[test]
fn a_star_and_image_names_show_on_the_user_turn() {
    let starred = ShareItem::User {
        time: None,
        text: "keep".to_owned(),
        starred: true,
        attachments: vec!["trace.png".to_owned(), "map.png".to_owned()],
    };
    let text = render_markdown("T", &[starred]);

    assert!(text.contains("## You ★\n"));
    assert!(text.contains("Images: trace.png, map.png\n"));
}

#[test]
fn tool_output_sits_in_a_fence_longer_than_any_backticks_inside() {
    let items = [tool("Ran `x`", Some("a ``` b\nline 2"))];
    let text = render_markdown("T", &items);

    assert!(text.contains("- Ran `x`\n\n  ````\n  a ``` b\n  line 2\n  ````\n"));
}

#[test]
fn thinking_and_notices_are_set_apart_from_replies() {
    let items = [
        ShareItem::Thinking {
            text: "line 1\nline 2".to_owned(),
        },
        ShareItem::Notice {
            text: "Forked from *Q*".to_owned(),
        },
    ];
    let text = render_markdown("T", &items);

    assert!(text.contains("> **Thinking**\n>\n> line 1\n> line 2\n"));
    assert!(text.contains("\n*Forked from \\*Q\\**\n"));
}

#[test]
fn a_title_with_line_breaks_stays_one_heading_line() {
    assert!(render_markdown("a\nb  c", &[]).starts_with("# a b c\n"));
}
