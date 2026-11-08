use markhor_contract::model_list::ModelInfo;

/* heading, blank line, then id - Label lines */
pub fn parse_models(text: &str) -> Vec<ModelInfo> {
    text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<ModelInfo> {
    let (id, rest) = line.split_once(" - ")?;
    let id = id.trim();

    if !valid_id(id) {
        return None;
    }

    let (label, flags) = split_flags(&clean(rest));

    Some(ModelInfo {
        id: id.to_owned(),
        label: if label.is_empty() {
            id.to_owned()
        } else {
            label
        },
        is_default: flags.contains("default"),
        efforts: None,
        context_window: None,
        accepts_images: None,
    })
}

/* an id goes into argv after --model */
fn valid_id(id: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.:[]=,/".contains(c);

    !id.is_empty() && !id.starts_with('-') && id.chars().all(allowed)
}

/* labels carry zero-width marks and doubled spaces */
fn clean(text: &str) -> String {
    let visible = text
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '\u{200b}'..='\u{200d}' | '\u{feff}'));

    visible
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/* trailing (current, default) flags are not the name */
fn split_flags(label: &str) -> (String, String) {
    let flagged = label
        .strip_suffix(')')
        .and_then(|head| head.rsplit_once(" ("));

    match flagged {
        Some((name, flags)) if flags.contains("current") || flags.contains("default") => {
            (name.to_owned(), flags.to_owned())
        }
        _ => (label.to_owned(), String::new()),
    }
}

#[cfg(test)]
#[path = "cursor-model-list-tests.rs"]
mod tests;
