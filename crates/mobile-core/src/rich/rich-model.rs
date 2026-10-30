/* Derived from Zeron (MIT, © 2026 Wing) */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InlineSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    /* https, http or markhor only (X7) */
    pub link: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ColumnAlign {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ListItem {
    pub checked: Option<bool>,
    /* nested lists live here */
    pub blocks: Vec<RichBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableCell {
    pub spans: Vec<InlineSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RichBlock {
    Paragraph {
        spans: Vec<InlineSpan>,
    },
    Heading {
        level: u8,
        spans: Vec<InlineSpan>,
    },
    List {
        ordered: bool,
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Quote {
        blocks: Vec<RichBlock>,
    },
    Table {
        aligns: Vec<ColumnAlign>,
        header: Vec<TableCell>,
        rows: Vec<Vec<TableCell>>,
    },
    Rule,
}
