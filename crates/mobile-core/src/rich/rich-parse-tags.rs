use pulldown_cmark::{Alignment, CodeBlockKind, HeadingLevel, Tag};

use crate::rich::rich_mend::Leaf;
use crate::rich::rich_model::ColumnAlign;
use crate::rich::rich_parse_node::Node;

fn level(value: HeadingLevel) -> u8 {
    match value {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn align(value: Alignment) -> ColumnAlign {
    match value {
        Alignment::Center => ColumnAlign::Center,
        Alignment::Right => ColumnAlign::End,
        Alignment::None | Alignment::Left => ColumnAlign::Start,
    }
}

pub fn node_of(tag: &Tag) -> Option<Node> {
    Some(match tag {
        Tag::Paragraph | Tag::HtmlBlock => Node::Para(Vec::new()),
        Tag::Heading { level: l, .. } => Node::Heading(level(*l), Vec::new()),
        Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
            let language = info.split_whitespace().next().map(str::to_owned);

            Node::Code(language, String::new())
        }
        Tag::CodeBlock(CodeBlockKind::Indented) => Node::Code(None, String::new()),
        Tag::BlockQuote(_) => Node::Quote(Vec::new()),
        Tag::List(start) => Node::List(start.is_some(), *start, Vec::new()),
        Tag::Item => Node::Item(None, Vec::new(), Vec::new()),
        Tag::Table(aligns) => Node::Table(
            aligns.iter().copied().map(align).collect(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
        Tag::TableCell => Node::Cell(Vec::new()),
        _ => return None,
    })
}

pub fn leaf_kind(tag: &Tag) -> Leaf {
    match tag {
        Tag::Paragraph | Tag::Item => Leaf::Paragraph,
        Tag::Heading { .. } => Leaf::Heading,
        Tag::CodeBlock(CodeBlockKind::Fenced(_)) => Leaf::Code,
        _ => Leaf::Other,
    }
}
