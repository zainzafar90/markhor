pub struct Lang {
    pub keywords: &'static [&'static str],
    pub line_comments: &'static [&'static str],
    pub block_comment: Option<(&'static str, &'static str)>,
    pub quotes: &'static [char],
    pub multiline_quotes: &'static [char],
    pub triple_quotes: &'static [char],
}

pub enum Syntax {
    Code(&'static Lang),
    Diff,
}

use super::codecolour_lang_tables::*;
use super::codecolour_lang_tables_more::*;

pub fn lookup(tag: &str) -> Option<Syntax> {
    let lang = match tag.trim().to_ascii_lowercase().as_str() {
        "rust" | "rs" => &RUST,
        "typescript" | "ts" | "tsx" | "javascript" | "js" | "jsx" | "mjs" => &JS,
        "python" | "py" => &PYTHON,
        "swift" => &SWIFT,
        "kotlin" | "kt" => &KOTLIN,
        "go" | "golang" => &GO,
        "json" | "jsonc" => &JSON,
        "bash" | "sh" | "shell" | "zsh" => &BASH,
        "diff" | "patch" => return Some(Syntax::Diff),
        _ => return None,
    };

    Some(Syntax::Code(lang))
}
