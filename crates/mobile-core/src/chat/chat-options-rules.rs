use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_options::{OptionField, OptionToggle};

const FAST_SINCE: (u32, u32) = (4, 5);

/* mirrors option-settings.rs in adapter-claude */
fn opus_version(model: &str) -> Option<(u32, u32)> {
    let mut parts = model.strip_prefix("claude-opus-")?.split('-');
    let major = parts.next()?.parse().ok()?;
    let minor = parts
        .next()
        .filter(|part| part.len() <= 2)
        .and_then(|part| part.parse().ok())
        .unwrap_or(0);

    Some((major, minor))
}

pub fn supported(agent: AgentKind, model: &str, field: OptionField) -> bool {
    if agent != AgentKind::Claude {
        return false;
    }

    let base = model.split('[').next().unwrap_or(model);

    match field {
        OptionField::Thinking => base.starts_with("claude-haiku-4-5"),
        OptionField::FastMode => match opus_version(base) {
            Some(version) => version >= FAST_SINCE,
            None => base == "opus",
        },
    }
}

/* unset: fast off, thinking on */
pub fn toggles(
    agent: AgentKind,
    model: &str,
    fast: Option<bool>,
    thinking: Option<bool>,
) -> Vec<OptionToggle> {
    let rows = [
        (OptionField::FastMode, "Fast mode", fast == Some(true)),
        (OptionField::Thinking, "Thinking", thinking != Some(false)),
    ];

    rows.into_iter()
        .filter(|(field, _, _)| supported(agent, model, *field))
        .map(|(field, label, on)| OptionToggle {
            field,
            label: label.to_owned(),
            on,
        })
        .collect()
}

#[cfg(test)]
#[path = "chat-options-rules-tests.rs"]
mod tests;
