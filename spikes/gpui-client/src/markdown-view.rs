use gpui::{
    AnyElement, FontStyle, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled,
    StyledText, div, px, rgb,
};

use crate::markdown_model::{Inline, MdNode, Span};

pub const MONO_FONT: &str = "Menlo";
const CODE_BG: u32 = 0x1e1f24;
const INLINE_CODE_BG: u32 = 0x2c2e36;
const MUTED: u32 = 0x9aa0aa;
const RULE: u32 = 0x3a3d45;

fn highlight(span: Span) -> HighlightStyle {
    match span {
        Span::Strong => HighlightStyle {
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        },
        Span::Emphasis => HighlightStyle {
            font_style: Some(FontStyle::Italic),
            ..Default::default()
        },
        Span::Code => HighlightStyle {
            background_color: Some(rgb(INLINE_CODE_BG).into()),
            ..Default::default()
        },
    }
}

fn styled(inline: &Inline) -> StyledText {
    let spans = inline
        .spans
        .iter()
        .filter(|(range, _)| !range.is_empty())
        .map(|(range, span)| (range.clone(), highlight(*span)));

    StyledText::new(inline.text.clone()).with_highlights(spans)
}

fn heading_size(level: u8) -> f32 {
    match level {
        1 => 22.,
        2 => 19.,
        3 => 17.,
        _ => 15.,
    }
}

fn render_node(node: &MdNode) -> AnyElement {
    match node {
        MdNode::Heading { level, inline } => div()
            .pt_1()
            .text_size(px(heading_size(*level)))
            .font_weight(FontWeight::SEMIBOLD)
            .child(styled(inline))
            .into_any_element(),
        MdNode::Paragraph(inline) => div().child(styled(inline)).into_any_element(),
        MdNode::Quote(inline) => div()
            .pl_3()
            .border_l_2()
            .border_color(rgb(RULE))
            .text_color(rgb(MUTED))
            .child(styled(inline))
            .into_any_element(),
        MdNode::Item { depth, inline } => div()
            .flex()
            .pl(px(14. * *depth as f32))
            .gap_2()
            .child("•")
            .child(div().flex_1().child(styled(inline)))
            .into_any_element(),
        MdNode::Code(code) => div()
            .p_3()
            .rounded_md()
            .bg(rgb(CODE_BG))
            .font_family(MONO_FONT)
            .text_size(px(12.5))
            .child(code.clone())
            .into_any_element(),
        MdNode::Rule => div().h(px(1.)).bg(rgb(RULE)).into_any_element(),
    }
}

pub fn render_markdown(nodes: &[MdNode]) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(nodes.iter().map(render_node))
}
