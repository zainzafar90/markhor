use markhor_contract::agent_cli::{ProviderSignIn, SignInState};
use markhor_contract::stderr_redact::redact_line;
use serde_json::Value;

use crate::agent_cli::escapes::strip_escapes;

const LABEL_CHARS: usize = 80;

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

/* a label is shown, so redact it */
fn label(text: &str) -> Option<String> {
    let text = redact_line(text.trim());

    (!text.is_empty()).then(|| text.chars().take(LABEL_CHARS).collect())
}

fn json_object(text: &str) -> Option<Value> {
    let (start, end) = (text.find('{')?, text.rfind('}')?);

    serde_json::from_str(text.get(start..=end)?).ok()
}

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

/* never reads the key line */
pub fn parse_codex(text: &str) -> SignIn {
    let text = strip_escapes(text).to_lowercase();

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

#[path = "agent-cli-parse-cursor.rs"]
mod cursor;
pub use cursor::parse_cursor;
#[path = "agent-cli-parse-opencode.rs"]
mod opencode;
pub use opencode::parse_opencode;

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
