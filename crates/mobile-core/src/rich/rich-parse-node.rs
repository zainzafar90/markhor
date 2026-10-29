use crate::rich::rich_build::link_allowed;
use crate::rich::rich_model::{ColumnAlign, ListItem, RichBlock, Span, TableCell};

pub enum Node {
    Para(Vec<Span>),
    Heading(u8, Vec<Span>),
    Code(Option<String>, String),
    Quote(Vec<RichBlock>),
    List(bool, Option<u64>, Vec<ListItem>),
    Item(Option<bool>, Vec<RichBlock>, Vec<Span>),
    Table(
        Vec<ColumnAlign>,
        Vec<TableCell>,
        Vec<Vec<TableCell>>,
        Vec<TableCell>,
    ),
    Cell(Vec<Span>),
}

#[derive(Default, Clone)]
pub struct Style {
    pub bold: u32,
    pub italic: u32,
    pub strike: u32,
    pub link: Option<String>,
}

pub fn span(text: &str, style: &Style, code: bool) -> Span {
    Span {
        text: text.to_owned(),
        bold: style.bold > 0,
        italic: style.italic > 0,
        strike: style.strike > 0,
        code,
        link: style.link.clone().filter(|target| link_allowed(target)),
    }
}

fn merged(spans: &mut Vec<Span>, next: Span) {
    if let Some(last) = spans.last_mut()
        && !last.code
        && !next.code
        && (last.bold, last.italic, last.strike, &last.link)
            == (next.bold, next.italic, next.strike, &next.link)
    {
        last.text.push_str(&next.text);

        return;
    }

    spans.push(next);
}

impl Node {
    pub fn spans(&mut self) -> Option<&mut Vec<Span>> {
        match self {
            Self::Para(spans) | Self::Heading(_, spans) | Self::Cell(spans) => Some(spans),
            Self::Item(_, _, loose) => Some(loose),
            _ => None,
        }
    }

    pub fn push_span(&mut self, next: Span) {
        if let Some(spans) = self.spans() {
            merged(spans, next);
        }
    }

    pub fn push_text(&mut self, text: &str) {
        if let Self::Code(_, body) = self {
            body.push_str(text);
        }
    }

    pub fn flush_loose(&mut self) {
        if let Self::Item(_, blocks, loose) = self
            && !loose.is_empty()
        {
            blocks.push(RichBlock::Paragraph {
                spans: std::mem::take(loose),
            });
        }
    }

    pub fn adopt(&mut self, block: RichBlock) {
        self.flush_loose();

        match self {
            Self::Quote(blocks) | Self::Item(_, blocks, _) => blocks.push(block),
            _ => {}
        }
    }

    pub fn finish(mut self) -> Option<RichBlock> {
        self.flush_loose();

        match self {
            Self::Para(spans) => Some(RichBlock::Paragraph { spans }),
            Self::Heading(level, spans) => Some(RichBlock::Heading { level, spans }),
            Self::Code(language, text) => Some(RichBlock::Code { language, text }),
            Self::Quote(blocks) => Some(RichBlock::Quote { blocks }),
            Self::List(ordered, start, items) => Some(RichBlock::List {
                ordered,
                start,
                items,
            }),
            Self::Table(aligns, header, rows, _) => Some(RichBlock::Table {
                aligns,
                header,
                rows,
            }),
            Self::Item(..) | Self::Cell(_) => None,
        }
    }
}
