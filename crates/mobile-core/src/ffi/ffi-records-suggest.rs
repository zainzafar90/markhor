#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TriggerKind {
    Slash,
    Mention,
}

/* start..end in UTF-16 units */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ComposerTrigger {
    pub kind: TriggerKind,
    pub query: String,
    pub start: u32,
    pub end: u32,
    pub at_start: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Suggestion {
    pub label: String,
    pub detail: Option<String>,
    /* what replaces the typed token */
    pub insert: String,
    pub folder: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Suggestions {
    pub items: Vec<Suggestion>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AppliedSuggestion {
    pub text: String,
    /* UTF-16 units */
    pub caret: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MentionChip {
    pub path: String,
    pub name: String,
    pub folder: bool,
}
