use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::rich::rich_mend::Leaf;
use crate::rich::rich_model::{ListItem, RichBlock, TableCell};
use crate::rich::rich_parse_node::{Node, Style, span};
use crate::rich::rich_parse_tags::{leaf_kind, node_of};

pub struct Leafy {
    pub kind: Leaf,
    pub start: usize,
    pub end: usize,
}

pub struct Parsed {
    pub blocks: Vec<RichBlock>,
    pub tops: Vec<(usize, usize)>,
    pub leaf: Option<Leafy>,
}

struct Builder {
    stack: Vec<Node>,
    blocks: Vec<RichBlock>,
    style: Style,
}

impl Builder {
    fn place(&mut self, block: RichBlock) {
        match self.stack.last_mut() {
            Some(parent) => parent.adopt(block),
            None => self.blocks.push(block),
        }
    }

    fn close(&mut self) {
        let Some(node) = self.stack.pop() else {
            return;
        };

        match (node, self.stack.last_mut()) {
            (Node::Item(checked, mut blocks, loose), Some(Node::List(_, _, items))) => {
                if !loose.is_empty() {
                    blocks.push(RichBlock::Paragraph { spans: loose });
                }

                items.push(ListItem { checked, blocks });
            }
            (Node::Cell(spans), Some(Node::Table(_, _, _, row))) => {
                row.push(TableCell { spans });
            }
            (done, _) => {
                if let Some(block) = done.finish() {
                    self.place(block);
                }
            }
        }
    }
}

pub fn parse(source: &str) -> Parsed {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH;
    let mut build = Builder {
        stack: Vec::new(),
        blocks: Vec::new(),
        style: Style::default(),
    };
    let (mut tops, mut leaf) = (Vec::new(), None);

    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match event {
            Event::Start(tag) => start(&mut build, &tag, range.start, &mut tops, &mut leaf),
            Event::End(end) => finish(&mut build, &end, range.end, &mut leaf),
            Event::Text(text) => text_in(&mut build, &text, false),
            Event::Code(text) | Event::DisplayMath(text) => text_in(&mut build, &text, true),
            /* single dollar stays literal, like web default */
            Event::InlineMath(_) => text_in(&mut build, &source[range], false),
            Event::Html(text) | Event::InlineHtml(text) => text_in(&mut build, &text, false),
            Event::SoftBreak => text_in(&mut build, "\n", false),
            Event::HardBreak => text_in(&mut build, "\n", false),
            Event::TaskListMarker(done) => {
                if let Some(Node::Item(checked, ..)) = build.stack.last_mut() {
                    *checked = Some(done);
                }
            }
            Event::Rule => build.place(RichBlock::Rule),
            _ => {}
        }
    }

    Parsed {
        blocks: build.blocks,
        tops,
        leaf,
    }
}

fn start(
    build: &mut Builder,
    tag: &Tag,
    at: usize,
    tops: &mut Vec<(usize, usize)>,
    leaf: &mut Option<Leafy>,
) {
    match tag {
        Tag::Strong => build.style.bold += 1,
        Tag::Emphasis => build.style.italic += 1,
        Tag::Strikethrough => build.style.strike += 1,
        Tag::Link { dest_url, .. } => build.style.link = Some(dest_url.to_string()),
        Tag::TableHead | Tag::TableRow => {
            if let Some(Node::Table(_, _, _, row)) = build.stack.last_mut() {
                row.clear();
            }
        }
        _ => {
            let Some(node) = node_of(tag) else {
                return;
            };

            if build.stack.is_empty() {
                tops.push((at, build.blocks.len()));
            }

            *leaf = Some(Leafy {
                kind: leaf_kind(tag),
                start: at,
                end: usize::MAX,
            });
            build.stack.push(node);
        }
    }
}

fn finish(build: &mut Builder, end: &TagEnd, at: usize, leaf: &mut Option<Leafy>) {
    match end {
        TagEnd::Strong => build.style.bold = build.style.bold.saturating_sub(1),
        TagEnd::Emphasis => build.style.italic = build.style.italic.saturating_sub(1),
        TagEnd::Strikethrough => build.style.strike = build.style.strike.saturating_sub(1),
        TagEnd::Link => build.style.link = None,
        TagEnd::TableHead => {
            if let Some(Node::Table(_, header, _, row)) = build.stack.last_mut() {
                *header = std::mem::take(row);
            }
        }
        TagEnd::TableRow => {
            if let Some(Node::Table(_, _, rows, row)) = build.stack.last_mut() {
                rows.push(std::mem::take(row));
            }
        }
        TagEnd::Image | TagEnd::FootnoteDefinition | TagEnd::MetadataBlock(_) => {}
        _ => {
            if let Some(found) = leaf.as_mut().filter(|found| found.end == usize::MAX) {
                found.end = at;
            }

            build.close();
        }
    }
}

fn text_in(build: &mut Builder, text: &str, code: bool) {
    let styled = span(text, &build.style, code);

    match build.stack.last_mut() {
        Some(node @ Node::Code(..)) => node.push_text(text),
        Some(node) => node.push_span(styled),
        None => {}
    }
}
