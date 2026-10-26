use zenro_contract::share::ShareItem;

use crate::share::redact::redact_text;

struct Hider<'a> {
    home: &'a str,
    hidden: u32,
}

impl Hider<'_> {
    fn hide(&mut self, text: String) -> String {
        let found = redact_text(&text, self.home);

        self.hidden += found.hidden;

        found.text
    }

    fn item(&mut self, item: ShareItem) -> ShareItem {
        match item {
            ShareItem::User {
                time,
                text,
                starred,
                attachments,
            } => ShareItem::User {
                time,
                text: self.hide(text),
                starred,
                attachments: attachments
                    .into_iter()
                    .map(|name| self.hide(name))
                    .collect(),
            },
            ShareItem::Agent { agent, model } => ShareItem::Agent {
                agent,
                model: self.hide(model),
            },
            ShareItem::Reply { text } => ShareItem::Reply {
                text: self.hide(text),
            },
            ShareItem::Tool { line, output } => ShareItem::Tool {
                line: self.hide(line),
                output: output.map(|text| self.hide(text)),
            },
            ShareItem::Thinking { text } => ShareItem::Thinking {
                text: self.hide(text),
            },
            ShareItem::Notice { text } => ShareItem::Notice {
                text: self.hide(text),
            },
        }
    }
}

/* every text field; the count is what the preview reports */
pub fn redact_items(items: Vec<ShareItem>, home: &str) -> (Vec<ShareItem>, u32) {
    let mut hider = Hider { home, hidden: 0 };
    let items = items.into_iter().map(|item| hider.item(item)).collect();

    (items, hider.hidden)
}

pub fn redact_title(title: &str, home: &str) -> (String, u32) {
    let found = redact_text(title, home);

    (found.text, found.hidden)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_text_is_redacted_and_the_values_counted() {
        let secret = "sk-ant-api03-abcdefghijklmnopqrstuvwx";
        let items = vec![
            ShareItem::User {
                time: None,
                text: format!("use {secret}"),
                starred: false,
                attachments: vec![format!("{secret}.png")],
            },
            ShareItem::Reply {
                text: format!("key {secret}"),
            },
            ShareItem::Tool {
                line: format!("Ran `curl -H {secret}`"),
                output: Some(format!("echo {secret}")),
            },
            ShareItem::Thinking {
                text: secret.to_owned(),
            },
            ShareItem::Notice {
                text: format!("see /Users/zain/x {secret}"),
            },
        ];
        let (found, hidden) = redact_items(items, "/Users/zain");
        let text = format!("{found:?}");

        assert!(!text.contains("sk-ant"), "{text}");
        assert!(text.contains("~/x"));
        assert_eq!(hidden, 7);
    }
}
