/* Gaps between spans are plain text */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CodeKind {
    Keyword,
    String,
    Comment,
    Number,
    Added,
    Removed,
}

/* UTF-16 offsets, end exclusive */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct CodeSpan {
    pub start: u32,
    pub end: u32,
    pub kind: CodeKind,
}
