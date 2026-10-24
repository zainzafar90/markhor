use std::ops::Range;

use gpui::SharedString;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Strong,
    Emphasis,
    Code,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inline {
    pub text: SharedString,
    pub spans: Vec<(Range<usize>, Span)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdNode {
    Heading { level: u8, inline: Inline },
    Paragraph(Inline),
    Quote(Inline),
    Item { depth: usize, inline: Inline },
    Code(SharedString),
    Rule,
}

#[derive(Default)]
struct Builder {
    nodes: Vec<MdNode>,
    text: String,
    spans: Vec<(Range<usize>, Span)>,
    open: Vec<(usize, Span)>,
    list_depth: usize,
    item_depth: usize,
    quote_depth: usize,
    code: Option<String>,
}

impl Builder {
    fn take_inline(&mut self) -> Inline {
        self.open.clear();

        Inline {
            text: std::mem::take(&mut self.text).into(),
            spans: std::mem::take(&mut self.spans),
        }
    }

    fn flush_item(&mut self) {
        if self.text.trim().is_empty() {
            return;
        }

        let inline = self.take_inline();

        self.nodes.push(MdNode::Item {
            depth: self.list_depth.max(1),
            inline,
        });
    }

    fn open_span(&mut self, span: Span) {
        self.open.push((self.text.len(), span));
    }

    fn close_span(&mut self) {
        if let Some((start, span)) = self.open.pop() {
            self.spans.push((start..self.text.len(), span));
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::List(_) => {
                self.flush_item();
                self.list_depth += 1;
            }
            Tag::Item => self.item_depth += 1,
            Tag::BlockQuote(_) => self.quote_depth += 1,
            Tag::CodeBlock(_) => self.code = Some(String::new()),
            Tag::Strong => self.open_span(Span::Strong),
            Tag::Emphasis => self.open_span(Span::Emphasis),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(level) => {
                let inline = self.take_inline();

                self.nodes.push(MdNode::Heading {
                    level: level as u8,
                    inline,
                });
            }
            TagEnd::Paragraph if self.item_depth > 0 => self.text.push(' '),
            TagEnd::Paragraph if self.quote_depth > 0 => {
                let inline = self.take_inline();

                self.nodes.push(MdNode::Quote(inline));
            }
            TagEnd::Paragraph => {
                let inline = self.take_inline();

                self.nodes.push(MdNode::Paragraph(inline));
            }
            TagEnd::List(_) => self.list_depth = self.list_depth.saturating_sub(1),
            TagEnd::Item => {
                self.flush_item();
                self.item_depth = self.item_depth.saturating_sub(1);
            }
            TagEnd::BlockQuote(_) => self.quote_depth = self.quote_depth.saturating_sub(1),
            TagEnd::CodeBlock => {
                let code = self.code.take().unwrap_or_default();

                self.nodes
                    .push(MdNode::Code(code.trim_end_matches('\n').to_owned().into()));
            }
            TagEnd::Strong | TagEnd::Emphasis => self.close_span(),
            _ => {}
        }
    }

    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match self.code.as_mut() {
                Some(code) => code.push_str(&text),
                None => self.text.push_str(&text),
            },
            Event::Code(text) => {
                self.open_span(Span::Code);
                self.text.push_str(&text);
                self.close_span();
            }
            Event::SoftBreak => self.text.push(' '),
            Event::HardBreak => self.text.push('\n'),
            Event::Rule => self.nodes.push(MdNode::Rule),
            _ => {}
        }
    }
}

/* ponytail: full reparse per delta, append-incremental if streaming costs show */
pub fn parse_markdown(text: &str) -> Vec<MdNode> {
    let mut builder = Builder::default();

    for event in Parser::new(text) {
        builder.event(event);
    }

    if let Some(code) = builder.code.take() {
        builder.nodes.push(MdNode::Code(code.into()));
    }

    if !builder.text.is_empty() {
        let inline = builder.take_inline();

        builder.nodes.push(MdNode::Paragraph(inline));
    }

    builder.nodes
}
