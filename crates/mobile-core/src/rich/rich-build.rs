use crate::files::files_link::chat_file_link;
use crate::rich::rich_model::{InlineSpan, ListItem, RichBlock, TableCell};

const SCHEMES: [&str; 3] = ["https://", "http://", "markhor://"];

pub fn link_allowed(target: &str) -> bool {
    let lower = target.trim().to_ascii_lowercase();

    SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
        || chat_file_link(target.to_owned()).is_some()
}

pub fn plain(text: &str) -> InlineSpan {
    InlineSpan {
        text: text.to_owned(),
        bold: false,
        italic: false,
        strike: false,
        code: false,
        link: None,
    }
}

pub fn bold(text: &str) -> InlineSpan {
    InlineSpan {
        bold: true,
        ..plain(text)
    }
}

pub fn italic(text: &str) -> InlineSpan {
    InlineSpan {
        italic: true,
        ..plain(text)
    }
}

pub fn code(text: &str) -> InlineSpan {
    InlineSpan {
        code: true,
        ..plain(text)
    }
}

pub fn link(text: &str, target: &str) -> InlineSpan {
    InlineSpan {
        link: link_allowed(target).then(|| target.to_owned()),
        ..plain(text)
    }
}

pub fn para(spans: Vec<InlineSpan>) -> RichBlock {
    RichBlock::Paragraph { spans }
}

pub fn text(text: &str) -> RichBlock {
    para(vec![plain(text)])
}

pub fn heading(level: u8, text: &str) -> RichBlock {
    RichBlock::Heading {
        level,
        spans: vec![plain(text)],
    }
}

pub fn fence(language: &str, text: &str) -> RichBlock {
    RichBlock::Code {
        language: Some(language.to_owned()),
        text: text.to_owned(),
    }
}

pub fn item(blocks: Vec<RichBlock>) -> ListItem {
    ListItem {
        checked: None,
        blocks,
    }
}

pub fn cell(text: &str) -> TableCell {
    TableCell {
        spans: vec![plain(text)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_app_links_survive() {
        assert!(link_allowed("https://markhor.test/a"));
        assert!(link_allowed("markhor://chat/1"));
        assert!(!link_allowed("javascript:alert(1)"));
        assert!(!link_allowed("file:///etc/passwd"));
        assert_eq!(link("x", "data:text/html,hi").link, None);
    }

    #[test]
    fn relative_file_links_survive_but_escapes_do_not() {
        assert!(link_allowed("src/main.rs#L3"));
        assert!(!link_allowed("../secret"));
    }
}
