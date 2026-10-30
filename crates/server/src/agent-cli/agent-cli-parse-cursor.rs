use markhor_contract::agent_cli::SignInState;

use super::{SignIn, label};
use crate::agent_cli::escapes::strip_escapes;

/* `cursor-agent status`: Logged in, Not logged in or Partially authenticated */
pub fn parse_cursor(text: &str) -> SignIn {
    let text = strip_escapes(text);
    let lower = text.to_lowercase();

    if lower.contains("not logged in") || lower.contains("partially authenticated") {
        return SignIn::of(SignInState::SignedOut, None);
    }

    if !lower.contains("logged in") {
        return SignIn::unknown();
    }

    SignIn::of(SignInState::SignedIn, account_of(&text, &lower))
}

/* newer builds may add "as <email>"; absent is fine */
fn account_of(text: &str, lower: &str) -> Option<String> {
    let at = lower.find("logged in as ")? + "logged in as ".len();

    label(text.get(at..)?.split_whitespace().next()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_status_lines_of_the_bundled_cli_read_as_their_states() {
        let signed_in = parse_cursor("\u{1b}[32m✓ Logged in\u{1b}[0m\n");

        assert_eq!(signed_in.state, SignInState::SignedIn);
        assert_eq!(
            parse_cursor("✗ Not logged in").state,
            SignInState::SignedOut
        );
        assert_eq!(
            parse_cursor("Partially authenticated (missing refresh token)").state,
            SignInState::SignedOut
        );
    }

    #[test]
    fn an_account_is_shown_only_when_the_cli_names_one() {
        let named = parse_cursor("Logged in as zain@example.com\n");

        assert_eq!(named.account.as_deref(), Some("zain@example.com"));
        assert_eq!(parse_cursor("Logged in").account, None);
    }

    #[test]
    fn errors_and_new_wording_stay_unknown() {
        assert_eq!(
            parse_cursor("Status check error: timeout"),
            SignIn::unknown()
        );
        assert_eq!(parse_cursor(""), SignIn::unknown());
    }
}
