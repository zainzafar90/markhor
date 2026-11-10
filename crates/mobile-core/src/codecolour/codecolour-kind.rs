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

/* start and end are UTF-16 code units, end exclusive; fit Swift NSRange and Kotlin String */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct CodeSpan {
    pub start: u32,
    pub end: u32,
    pub kind: CodeKind,
}
