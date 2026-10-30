use std::fmt;

use markhor_contract::session_import::ImportedRole;
use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/* user records that are not typed prompts */
const NOT_PROMPTS: &[&str] = &[
    "<command-name>",
    "<command-message>",
    "<local-command-stdout>",
    "<local-command-stderr>",
    "<local-command-caveat>",
    "<bash-input>",
    "<bash-stdout>",
    "<bash-stderr>",
    "[Request interrupted",
];
const REMINDER_OPEN: &str = "<system-reminder>";
const REMINDER_CLOSE: &str = "</system-reminder>";

/* one jsonl line; big unknown fields are skipped unread */
#[derive(Debug, Default, Deserialize)]
pub struct Record {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(rename = "isSidechain", default)]
    sidechain: Option<bool>,
    #[serde(rename = "isMeta", default)]
    meta: Option<bool>,
    #[serde(rename = "isCompactSummary", default)]
    compact: Option<bool>,
    #[serde(rename = "customTitle", default)]
    pub custom_title: Option<Value>,
    #[serde(rename = "aiTitle", default)]
    pub ai_title: Option<Value>,
    #[serde(default)]
    pub summary: Option<Value>,
    #[serde(default)]
    message: Option<Message>,
}

#[derive(Debug, Default, Deserialize)]
struct Message {
    #[serde(default)]
    content: Content,
}

/* the text of a string or of its text blocks */
#[derive(Debug, Default)]
struct Content(Option<String>);

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    text: Option<String>,
}

impl<'de> Deserialize<'de> for Content {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ContentVisitor)
    }
}

struct ContentVisitor;

impl<'de> Visitor<'de> for ContentVisitor {
    type Value = Content;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("message content")
    }

    fn visit_str<E>(self, text: &str) -> Result<Content, E> {
        Ok(Content(Some(text.to_owned())))
    }

    fn visit_unit<E>(self) -> Result<Content, E> {
        Ok(Content(None))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Content, A::Error> {
        let mut texts = Vec::new();

        while let Some(block) = seq.next_element::<Block>()? {
            if block.kind == "text"
                && let Some(text) = block.text
            {
                texts.push(text);
            }
        }

        Ok(Content((!texts.is_empty()).then(|| texts.join("\n"))))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Content, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}

        Ok(Content(None))
    }
}

/* None: the line is not a record */
pub fn parse_record(line: &str) -> Option<Record> {
    serde_json::from_str(line).ok()
}

impl Record {
    /* sidechains, meta and compact summaries are never shown */
    fn ours(&self) -> bool {
        self.sidechain != Some(true) && self.meta != Some(true) && self.compact != Some(true)
    }

    pub fn message(&self) -> Option<(ImportedRole, String)> {
        if !self.ours() {
            return None;
        }

        let text = self.message.as_ref()?.content.0.as_deref()?;

        match self.kind.as_str() {
            "user" => prompt_text(text).map(|text| (ImportedRole::User, text)),
            "assistant" => Some((ImportedRole::Assistant, text.trim().to_owned())),
            _ => None,
        }
    }
}

/* the typed prompt, without injected reminders */
pub fn prompt_text(raw: &str) -> Option<String> {
    let mut text = raw.to_owned();

    while let Some(start) = text.find(REMINDER_OPEN) {
        let end = text[start..]
            .find(REMINDER_CLOSE)
            .map_or(text.len(), |end| start + end + REMINDER_CLOSE.len());

        text.replace_range(start..end, "");
    }

    let text = text.trim();

    if text.is_empty() || NOT_PROMPTS.iter().any(|tag| text.starts_with(tag)) {
        return None;
    }

    Some(text.to_owned())
}

/* the agent's own title beats a derived one */
#[derive(Debug, Default)]
pub struct Titles {
    custom: Option<String>,
    ai: Option<String>,
    summary: Option<String>,
}

impl Titles {
    pub fn observe(&mut self, record: &Record) {
        if !record.ours() {
            return;
        }

        if let Some(custom) = record.custom_title.as_ref().and_then(Value::as_str) {
            let custom = custom.trim();

            self.custom = (!custom.is_empty()).then(|| custom.to_owned());
        }

        if let Some(ai) = non_empty(record.ai_title.as_ref()) {
            self.ai = Some(ai);
        }

        if record.kind == "summary"
            && let Some(summary) = non_empty(record.summary.as_ref())
        {
            self.summary = Some(summary);
        }
    }

    pub fn own(&self) -> Option<String> {
        self.custom
            .clone()
            .or_else(|| self.ai.clone())
            .or_else(|| self.summary.clone())
    }
}

fn non_empty(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim();

    (!text.is_empty()).then(|| text.to_owned())
}
