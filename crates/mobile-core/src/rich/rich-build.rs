use crate::rich::rich_model::{ListItem, RichBlock, Span, TableCell};

const SCHEMES: [&str; 3] = ["https://", "http://", "zenro://"];

pub fn link_allowed(target: &str) -> bool {
    let lower = target.trim().to_ascii_lowercase();

    SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
}

pub fn plain(text: &str) -> Span {
    Span {
        text: text.to_owned(),
        bold: false,
        italic: false,
        strike: false,
        code: false,
        link: None,
    }
}

pub fn bold(text: &str) -> Span {
    Span {
        bold: true,
        ..plain(text)
    }
}

pub fn italic(text: &str) -> Span {
    Span {
        italic: true,
        ..plain(text)
    }
}

pub fn code(text: &str) -> Span {
    Span {
        code: true,
        ..plain(text)
    }
}

pub fn link(text: &str, target: &str) -> Span {
    Span {
        link: link_allowed(target).then(|| target.to_owned()),
        ..plain(text)
    }
}

pub fn para(spans: Vec<Span>) -> RichBlock {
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
        assert!(link_allowed("https://zenro.test/a"));
        assert!(link_allowed("zenro://chat/1"));
        assert!(!link_allowed("javascript:alert(1)"));
        assert!(!link_allowed("file:///etc/passwd"));
        assert_eq!(link("x", "data:text/html,hi").link, None);
    }
}
