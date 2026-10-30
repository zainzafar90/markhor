use std::fmt;

use markhor_contract::session_import::ImportedRole;
use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/* injected context, never typed by the user */
const PREAMBLES: &[&str] = &[
    "<environment_context",
    "<user_instructions",
    "<INSTRUCTIONS",
    "<recommended_plugins",
    "<in-app-browser-context",
    "<turn_aborted",
    "# AGENTS.md instructions",
];

/* one rollout line; big unknown fields are skipped unread */
#[derive(Debug, Default, Deserialize)]
struct Line {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    payload: Payload,
}

#[derive(Debug, Default, Deserialize)]
struct Payload {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    source: Option<Value>,
    #[serde(default)]
    message: Option<Value>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    content: Content,
}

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
        formatter.write_str("item content")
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
            if matches!(block.kind.as_str(), "input_text" | "output_text")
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    pub id: String,
    pub cwd: Option<String>,
    /* a sub-agent's own rollout, not a session */
    pub subagent: bool,
}

/* the session_meta first line */
pub fn parse_meta(line: &str) -> Option<Meta> {
    let line: Line = serde_json::from_str(line).ok()?;

    if line.kind != "session_meta" {
        return None;
    }

    let subagent =
        line.payload.source.as_ref().is_some_and(|source| {
            source.get("subagent").is_some() || source.get("subAgent").is_some()
        });

    Some(Meta {
        id: line.payload.id?,
        cwd: line.payload.cwd,
        subagent,
    })
}

/* event messages are clean; items are the fallback */
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Event(ImportedRole, String),
    Item(ImportedRole, String),
}

pub fn parse_said(line: &str) -> Option<Said> {
    let line: Line = serde_json::from_str(line).ok()?;
    let payload = line.payload;

    match (line.kind.as_str(), payload.kind.as_str()) {
        ("event_msg", "user_message") => {
            let text = payload.message?.as_str()?.trim().to_owned();

            Some(Said::Event(ImportedRole::User, text))
        }
        ("event_msg", "agent_message") => {
            let text = payload.message?.as_str()?.trim().to_owned();

            Some(Said::Event(ImportedRole::Assistant, text))
        }
        ("response_item", "message") => item_said(payload.role.as_deref(), payload.content.0?),
        _ => None,
    }
}

fn item_said(role: Option<&str>, text: String) -> Option<Said> {
    match role? {
        "user" if !is_preamble(&text) => Some(Said::Item(ImportedRole::User, text)),
        "assistant" => Some(Said::Item(ImportedRole::Assistant, text)),
        _ => None,
    }
}

pub fn is_preamble(text: &str) -> bool {
    let text = text.trim_start();

    PREAMBLES.iter().any(|preamble| text.starts_with(preamble))
}

/* a JSON string field from a cut-off first line */
pub fn string_field(bytes: &[u8], key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let text = std::str::from_utf8(bytes).ok().or_else(|| {
        let valid = std::str::from_utf8(bytes).err()?.valid_up_to();

        std::str::from_utf8(&bytes[..valid]).ok()
    })?;
    let start = text.find(&needle)? + needle.len();
    let rest = text[start..].trim_start();

    serde_json::Deserializer::from_str(rest)
        .into_iter::<String>()
        .next()?
        .ok()
}
