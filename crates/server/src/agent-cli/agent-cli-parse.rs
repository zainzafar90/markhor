use serde_json::Value;
use zenro_contract::agent_cli::{ProviderSignIn, SignInState};
use zenro_contract::stderr_redact::redact_line;

const LABEL_CHARS: usize = 80;

/* what a status command told us; nothing else is kept */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignIn {
    pub state: SignInState,
    pub account: Option<String>,
    pub providers: Vec<ProviderSignIn>,
}

impl SignIn {
    pub fn unknown() -> Self {
        Self::of(SignInState::Unknown, None)
    }

    fn of(state: SignInState, account: Option<String>) -> Self {
        Self {
            state,
            account,
            providers: Vec::new(),
        }
    }
}

/* a label is shown, so it is redacted and short */
fn label(text: &str) -> Option<String> {
    let text = redact_line(text.trim());

    (!text.is_empty()).then(|| text.chars().take(LABEL_CHARS).collect())
}

pub fn strip_ansi(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            kept.push(c);
            continue;
        }

        if chars.peek() == Some(&'[') {
            chars.by_ref().find(|c| c.is_ascii_alphabetic());
        }
    }

    kept
}

/* the JSON object inside text that may carry warnings around it */
fn json_object(text: &str) -> Option<Value> {
    let (start, end) = (text.find('{')?, text.rfind('}')?);

    serde_json::from_str(text.get(start..=end)?).ok()
}

/* `claude auth status --json`; a reply without loggedIn is Unknown */
pub fn parse_claude(text: &str) -> SignIn {
    let Some(status) = json_object(text) else {
        return SignIn::unknown();
    };

    match status.get("loggedIn").and_then(Value::as_bool) {
        Some(true) => {
            let account = ["email", "authMethod"]
                .iter()
                .find_map(|key| status.get(*key).and_then(Value::as_str))
                .and_then(label);

            SignIn::of(SignInState::SignedIn, account)
        }
        Some(false) => SignIn::of(SignInState::SignedOut, None),
        None => SignIn::unknown(),
    }
}

/* `codex login status`; the key line is never read for a label */
pub fn parse_codex(text: &str) -> SignIn {
    let text = strip_ansi(text).to_lowercase();

    if text.contains("not logged in") {
        return SignIn::of(SignInState::SignedOut, None);
    }

    if !text.contains("logged in") {
        return SignIn::unknown();
    }

    let how = if text.contains("chatgpt") {
        Some("ChatGPT".to_owned())
    } else if text.contains("api key") {
        Some("API key".to_owned())
    } else {
        None
    };

    SignIn::of(SignInState::SignedIn, how)
}

const KINDS: [&str; 3] = ["oauth", "api", "wellknown"];

/* the provider name before its credential kind */
fn provider_of(line: &str) -> Option<String> {
    let rest = line.trim_start_matches(['│', '●', ' ']).trim();
    let mut words: Vec<&str> = rest.split_whitespace().collect();

    if words.last().is_some_and(|word| KINDS.contains(word)) {
        words.pop();
    }

    label(&words.join(" "))
}

/* `opencode auth list`: the Credentials block, not the Environment one */
pub fn parse_opencode(text: &str) -> SignIn {
    let text = strip_ansi(text);
    let mut in_credentials = false;
    let mut seen_block = false;
    let mut providers = Vec::new();

    for line in text.lines() {
        let plain = line.trim_start_matches(['│', '┌', '└', ' ']);

        if plain.starts_with("Credentials") {
            (in_credentials, seen_block) = (true, true);
        } else if plain.starts_with("Environment") {
            in_credentials = false;
        } else if in_credentials && line.trim_start().starts_with('●') {
            providers.extend(provider_of(line));
        }
    }

    if !seen_block {
        return SignIn::unknown();
    }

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

/* `pi auth check --json`: only `status` is read, never a credential */
pub fn parse_pi_provider(provider: &str, text: &str) -> ProviderSignIn {
    let state = match json_object(text)
        .as_ref()
        .and_then(|status| status.get("status"))
        .and_then(Value::as_str)
    {
        Some("ready") => SignInState::SignedIn,
        Some("not_ready") => SignInState::SignedOut,
        _ => SignInState::Unknown,
    };

    ProviderSignIn {
        provider: provider.to_owned(),
        state,
    }
}

/* any ready provider signs pi in; an unreadable one is not a "no" */
pub fn merge_pi(providers: Vec<ProviderSignIn>) -> SignIn {
    let has = |wanted: SignInState| providers.iter().any(|each| each.state == wanted);
    let state = if has(SignInState::SignedIn) {
        SignInState::SignedIn
    } else if has(SignInState::Unknown) {
        SignInState::Unknown
    } else {
        SignInState::SignedOut
    };

    SignIn {
        state,
        account: None,
        providers,
    }
}

#[cfg(test)]
#[path = "agent-cli-parse-tests.rs"]
mod tests;
