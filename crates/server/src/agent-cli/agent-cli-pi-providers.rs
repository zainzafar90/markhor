use crate::agent_cli::spec::PI_PROVIDERS;

const MAX_NAMES: usize = 16;
const MAX_NAME_LEN: usize = 64;

pub const LIST_MODELS_ARGS: [&str; 1] = ["--list-models"];

/* names become command arguments */
fn is_safe(name: &str) -> bool {
    let mut chars = name.chars();

    name.len() <= MAX_NAME_LEN
        && chars
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/* the first column of pi's model table */
pub fn listed_provider_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = text
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| is_safe(name))
        .map(str::to_owned)
        .collect();

    names.sort();
    names.dedup();
    names.truncate(MAX_NAMES);

    names
}

/* the fixed list first, then any other listed provider */
pub fn providers_to_check(listing: Option<&str>) -> Vec<String> {
    let mut all: Vec<String> = PI_PROVIDERS.iter().map(|name| (*name).to_owned()).collect();

    for name in listing.map(listed_provider_names).unwrap_or_default() {
        if !all.contains(&name) {
            all.push(name);
        }
    }

    all
}

#[cfg(test)]
#[path = "agent-cli-pi-providers-tests.rs"]
mod tests;
