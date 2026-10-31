use std::collections::HashSet;

use markhor_contract::question::{AgentQuestion, QuestionOption};
use serde::Deserialize;
use serde_json::Value;

const MAX_FIELDS: usize = 16;
const MAX_OPTIONS: usize = 64;
const MAX_TEXT: usize = 4 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FormOption {
    pub value: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Choice,
    Multi,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub key: String,
    pub kind: FieldKind,
    pub header: String,
    pub question: String,
    pub options: Vec<FormOption>,
    pub custom: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingForm {
    pub session: String,
    pub fields: Vec<FormField>,
}

#[derive(Deserialize)]
struct RawField {
    #[serde(rename = "type")]
    kind: String,
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    options: Vec<FormOption>,
    #[serde(default)]
    custom: bool,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    when: Vec<Value>,
}

pub fn form_fields(title: &str, fields: &Value) -> Option<Vec<FormField>> {
    let raw = Vec::<RawField>::deserialize(fields).ok()?;

    if raw.is_empty() || raw.len() > MAX_FIELDS {
        return None;
    }

    let fields: Vec<FormField> = raw
        .into_iter()
        .map(|field| form_field(title, field))
        .collect::<Option<_>>()?;

    let keys: HashSet<&str> = fields.iter().map(|field| field.key.as_str()).collect();

    (keys.len() == fields.len()).then_some(fields)
}

fn form_field(title: &str, raw: RawField) -> Option<FormField> {
    let kind = match (raw.kind.as_str(), raw.options.is_empty()) {
        ("string", true) => FieldKind::Text,
        ("string", false) => FieldKind::Choice,
        ("multiselect", false) => FieldKind::Multi,
        _ => return None,
    };

    if raw.hidden || !raw.when.is_empty() || !options_fit(&raw.options) {
        return None;
    }

    let header = first_set([&raw.title, title]);
    let question = first_set([&raw.description, &raw.title, title]);

    let fits = [&raw.key, &header, &question]
        .iter()
        .all(|text| text.len() <= MAX_TEXT);

    if !fits || raw.key.is_empty() {
        return None;
    }

    Some(FormField {
        key: raw.key,
        kind,
        header,
        question,
        options: raw.options,
        custom: raw.custom,
    })
}

/* labels pick values, so they must be unique */
fn options_fit(options: &[FormOption]) -> bool {
    let labels: HashSet<&str> = options.iter().map(|option| option.label.as_str()).collect();

    let short = options.iter().all(|option| {
        [&option.value, &option.label, &option.description]
            .iter()
            .all(|text| text.len() <= MAX_TEXT)
    });

    options.len() <= MAX_OPTIONS && labels.len() == options.len() && short
}

fn first_set<const N: usize>(texts: [&str; N]) -> String {
    texts
        .into_iter()
        .find(|text| !text.is_empty())
        .unwrap_or_default()
        .to_owned()
}

pub fn questions(fields: &[FormField]) -> Vec<AgentQuestion> {
    fields.iter().map(question).collect()
}

fn question(field: &FormField) -> AgentQuestion {
    AgentQuestion {
        id: field.key.clone(),
        header: field.header.clone(),
        question: field.question.clone(),
        options: field
            .options
            .iter()
            .map(|option| QuestionOption {
                label: option.label.clone(),
                description: option.description.clone(),
            })
            .collect(),
        multi_select: field.kind == FieldKind::Multi,
        allow_other: field.kind == FieldKind::Text || field.custom,
    }
}

#[cfg(test)]
#[path = "form-tests.rs"]
mod tests;
