use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::chat_state::{BlockBody, ChatBlock};
use crate::markdown_view::{MONO_FONT, render_markdown};

const USER_BG: u32 = 0x2a3550;
const MUTED: u32 = 0x8a909c;
const TOOL_BG: u32 = 0x23252b;

fn body(block: &ChatBlock) -> AnyElement {
    match &block.body {
        BlockBody::User(text) => div()
            .flex()
            .justify_end()
            .child(
                div()
                    .max_w(px(620.))
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(USER_BG))
                    .child(text.clone()),
            )
            .into_any_element(),
        BlockBody::Assistant { nodes, .. } => render_markdown(nodes).into_any_element(),
        BlockBody::Reasoning(text) => div()
            .text_color(rgb(MUTED))
            .italic()
            .child(text.clone())
            .into_any_element(),
        BlockBody::Tool(text) => div()
            .px_3()
            .py_1()
            .rounded_md()
            .bg(rgb(TOOL_BG))
            .font_family(MONO_FONT)
            .text_size(px(12.))
            .child(text.clone())
            .into_any_element(),
        BlockBody::Status(text) => div()
            .text_size(px(12.))
            .text_color(rgb(MUTED))
            .child(text.clone())
            .into_any_element(),
    }
}

pub fn render_block(block: &ChatBlock) -> AnyElement {
    div()
        .w_full()
        .px_6()
        .py_2()
        .child(body(block))
        .into_any_element()
}
