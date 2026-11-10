use super::reference::is_reference;

/* names and references only; a plain value is shown as is */
pub fn listing(entries: &[(String, String)]) -> String {
    entries
        .iter()
        .map(|(name, value)| {
            let shown = match is_reference(value) {
                true => value.as_str(),
                false => "(plain text value)",
            };

            format!("  {name} = {shown}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn refusal(root: &str, entries: &[(String, String)]) -> String {
    format!(
        "this project's markhor.json asks to set {} environment variable(s) and the owner has not approved them, so nothing was started:\n{}\nReview them, then run: markhor project-env approve {root}",
        entries.len(),
        listing(entries)
    )
}
