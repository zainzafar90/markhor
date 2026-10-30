use markhor_contract::agent_cli::{ProviderSignIn, SignInState};

use super::{SignIn, label};
use crate::agent_cli::escapes::strip_escapes;

const KINDS: [&str; 3] = ["oauth", "api", "wellknown"];

fn provider_of(line: &str) -> Option<String> {
    let rest = line.trim_start_matches(['│', '●', ' ']).trim();
    let mut words: Vec<&str> = rest.split_whitespace().collect();

    if words
        .last()
        .is_some_and(|word| KINDS.contains(word) || is_variable_name(word))
    {
        words.pop();
    }

    label(&words.join(" "))
}

/* the Environment block names the variable, never its value */
fn is_variable_name(word: &str) -> bool {
    word.contains('_')
        && word
            .chars()
            .all(|char| char.is_ascii_uppercase() || char.is_ascii_digit() || char == '_')
}

/* opencode 2 prints provider, account, state columns */
fn table_provider(line: &str) -> Option<String> {
    let columns: Vec<&str> = line
        .split("  ")
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .collect();
    let state = columns.last()?;

    if columns.len() < 3 || !state.chars().all(|char| char.is_ascii_lowercase()) {
        return None;
    }

    label(columns[0])
}

fn boxed_providers(text: &str) -> Option<Vec<String>> {
    let mut listing = false;
    let mut seen_block = false;
    let mut providers: Vec<String> = Vec::new();

    for line in text.lines() {
        let plain = line.trim_start_matches(['│', '┌', '└', ' ']);

        if plain.starts_with("Credentials") {
            (listing, seen_block) = (true, true);
        } else if plain.starts_with("Environment") {
            listing = true;
        } else if listing && line.trim_start().starts_with('●') {
            let provider = provider_of(line);

            if let Some(provider) = provider.filter(|name| !providers.contains(name)) {
                providers.push(provider);
            }
        }
    }

    seen_block.then_some(providers)
}

fn table_providers(text: &str) -> Option<Vec<String>> {
    let mut providers: Vec<String> = Vec::new();

    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let provider = table_provider(line)?;

        if !providers.contains(&provider) {
            providers.push(provider);
        }
    }

    (!providers.is_empty()).then_some(providers)
}

pub fn parse_opencode(text: &str) -> SignIn {
    let text = strip_escapes(text);
    let Some(providers) = boxed_providers(&text).or_else(|| table_providers(&text)) else {
        return SignIn::unknown();
    };
    let state = match providers.is_empty() {
        true => SignInState::SignedOut,
        false => SignInState::SignedIn,
    };

    SignIn {
        state,
        account: None,
        providers: providers
            .into_iter()
            .map(|provider| ProviderSignIn {
                provider,
                state: SignInState::SignedIn,
            })
            .collect(),
    }
}
