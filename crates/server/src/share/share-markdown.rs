use zenro_contract::share::ShareItem;

use crate::share::fence::{close_fences, fence_for};

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn quote(text: &str) -> String {
    text.replace("\r\n", "\n")
        .lines()
        .map(|line| {
            if line.is_empty() {
                ">".to_owned()
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn indented(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("  {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn user_block(time: &Option<String>, starred: bool, text: &str, images: &[String]) -> String {
    let mut head = String::from("## You");

    if let Some(time) = time {
        head.push_str(&format!(" · {time}"));
    }

    if starred {
        head.push_str(" ★");
    }

    let mut block = format!("{head}\n\n{}", quote(text));

    if !images.is_empty() {
        block.push_str(&format!("\n\nImages: {}", images.join(", ")));
    }

    block
}

fn tool_block(line: &str, output: &Option<String>) -> String {
    let Some(output) = output else {
        return format!("- {line}");
    };
    let fence = fence_for(output);

    format!(
        "- {line}\n\n{}",
        indented(&format!("{fence}\n{}\n{fence}", output.trim_end()))
    )
}

fn thinking_block(text: &str) -> String {
    format!("> **Thinking**\n>\n{}", quote(text.trim_end()))
}

fn notice_block(text: &str) -> String {
    format!("*{}*", one_line(text).replace('*', "\\*"))
}

fn is_bare_tool(item: &ShareItem) -> bool {
    matches!(item, ShareItem::Tool { output: None, .. })
}

/* tool lines with no output join into one list */
fn blocks(items: &[ShareItem]) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut previous_bare = false;

    for item in items {
        let block = match item {
            ShareItem::User {
                time,
                text,
                starred,
                attachments,
            } => user_block(time, *starred, text, attachments),
            ShareItem::Agent { agent, model } => format!("**{agent} · {model}**"),
            ShareItem::Reply { text } => close_fences(text.trim_end()),
            ShareItem::Tool { line, output } => tool_block(line, output),
            ShareItem::Thinking { text } => thinking_block(text),
            ShareItem::Notice { text } => notice_block(text),
        };

        match blocks.last_mut() {
            Some(last) if previous_bare && is_bare_tool(item) => {
                last.push('\n');
                last.push_str(&block);
            }
            _ => blocks.push(block),
        }

        previous_bare = is_bare_tool(item);
    }

    blocks
}

/* deterministic: the same items give the same bytes */
pub fn render_markdown(title: &str, items: &[ShareItem]) -> String {
    let mut parts = vec![format!("# {}", one_line(title))];

    parts.extend(blocks(items));

    format!("{}\n", parts.join("\n\n"))
}

#[cfg(test)]
#[path = "share-markdown-tests.rs"]
mod tests;
