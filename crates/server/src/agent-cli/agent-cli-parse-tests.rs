use markhor_contract::agent_cli::{ProviderSignIn, SignInState};

use super::{SignIn, merge_pi, parse_claude, parse_codex, parse_opencode, parse_pi_provider};
use crate::agent_cli::escapes::strip_escapes;

#[test]
fn claude_logged_in_json_gives_the_email_as_the_label() {
    let got =
        parse_claude(r#"{"loggedIn":true,"authMethod":"claude.ai","email":"zain@example.com"}"#);

    assert_eq!(got.state, SignInState::SignedIn);
    assert_eq!(got.account.as_deref(), Some("zain@example.com"));
}

#[test]
fn claude_logged_out_json_is_signed_out_even_with_a_warning_around_it() {
    let got = parse_claude("warning: update available\n{\"loggedIn\":false}\n");

    assert_eq!(got.state, SignInState::SignedOut);
    assert_eq!(got.account, None);
}

#[test]
fn claude_output_of_an_unknown_shape_is_unknown_never_signed_in() {
    for text in [
        "",
        "not json",
        "{}",
        r#"{"loggedIn":"yes"}"#,
        r#"{"email":"a@b.c"}"#,
    ] {
        assert_eq!(parse_claude(text), SignIn::unknown(), "{text:?}");
    }
}

#[test]
fn codex_shows_how_it_is_signed_in_but_never_the_key() {
    let chatgpt = parse_codex("Logged in using ChatGPT\n");
    let key = parse_codex("Logged in using an API key - sk-proj-abcdefghijklmnop***\n");

    assert_eq!(chatgpt.account.as_deref(), Some("ChatGPT"));
    assert_eq!(key.state, SignInState::SignedIn);
    assert_eq!(key.account.as_deref(), Some("API key"));
}

#[test]
fn codex_not_logged_in_is_signed_out_not_signed_in() {
    assert_eq!(parse_codex("Not logged in\n").state, SignInState::SignedOut);
    assert_eq!(parse_codex("boom\n"), SignIn::unknown());
}

const OPENCODE_TWO: &str = "┌  Credentials ~/.local/share/opencode/auth.json\n│\n●  Anthropic oauth\n│\n●  OpenAI api\n│\n└  2 credentials\n\n┌  Environment\n│\n●  Google GEMINI_API_KEY\n│\n└  1 environment variable\n";

#[test]
fn opencode_lists_credential_and_environment_providers_without_the_variable_name() {
    let got = parse_opencode(OPENCODE_TWO);
    let names: Vec<&str> = got
        .providers
        .iter()
        .map(|each| each.provider.as_str())
        .collect();

    assert_eq!(got.state, SignInState::SignedIn);
    assert_eq!(names, ["Anthropic", "OpenAI", "Google"]);
}

#[test]
fn opencode_with_only_an_environment_provider_is_signed_in() {
    let got = parse_opencode(
        "┌  Credentials ~/x/auth.json\n│\n└  0 credentials\n\n┌  Environment\n│\n●  Google GEMINI_API_KEY\n│\n└  1 environment variable\n",
    );

    assert_eq!(got.state, SignInState::SignedIn);
    assert_eq!(got.providers.len(), 1);
}

#[test]
fn opencode_with_an_empty_credentials_block_is_signed_out() {
    let got = parse_opencode("┌  Credentials ~/x/auth.json\n│\n└  0 credentials\n");

    assert_eq!(got.state, SignInState::SignedOut);
    assert!(got.providers.is_empty());
}

const OPENCODE_TABLE: &str = "OpenCode Go       OpenCode Go 3     stored\nOpenCode Go       default           stored\nOpenCode Console  Default           stored\n";

#[test]
fn opencode_two_prints_a_plain_table_whose_providers_are_signed_in() {
    let got = parse_opencode(OPENCODE_TABLE);
    let names: Vec<&str> = got
        .providers
        .iter()
        .map(|each| each.provider.as_str())
        .collect();

    assert_eq!(got.state, SignInState::SignedIn);
    assert_eq!(names, ["OpenCode Go", "OpenCode Console"]);
}

#[test]
fn opencode_output_without_a_credentials_block_is_unknown() {
    assert_eq!(parse_opencode("something new\n"), SignIn::unknown());
}

#[test]
fn pi_reads_only_the_status_word_of_a_provider() {
    let ready = parse_pi_provider("anthropic", r#"{"status":"ready","provider":"anthropic"}"#);
    let not = parse_pi_provider(
        "openai",
        r#"{"status":"not_ready","reason":"provider_not_found"}"#,
    );
    let odd = parse_pi_provider("google", "crashed");

    assert_eq!(ready.state, SignInState::SignedIn);
    assert_eq!(not.state, SignInState::SignedOut);
    assert_eq!(odd.state, SignInState::Unknown);
}

fn provider(name: &str, state: SignInState) -> ProviderSignIn {
    ProviderSignIn {
        provider: name.to_owned(),
        state,
    }
}

#[test]
fn pi_is_signed_in_with_one_ready_provider_and_unknown_when_a_failed_check_could_hide_one() {
    let signed_in = merge_pi(vec![
        provider("a", SignInState::SignedOut),
        provider("b", SignInState::SignedIn),
    ]);
    let hidden = merge_pi(vec![
        provider("a", SignInState::SignedOut),
        provider("b", SignInState::Unknown),
    ]);
    let out = merge_pi(vec![provider("a", SignInState::SignedOut)]);

    assert_eq!(signed_in.state, SignInState::SignedIn);
    assert_eq!(hidden.state, SignInState::Unknown);
    assert_eq!(out.state, SignInState::SignedOut);
}

#[test]
fn colour_codes_are_removed_before_reading() {
    assert_eq!(strip_escapes("\u{1b}[32mLogged in\u{1b}[0m"), "Logged in");
}

#[test]
fn a_label_that_looks_like_a_secret_is_redacted() {
    let got = parse_claude(r#"{"loggedIn":true,"email":"sk-abcdefghijklmnopqrstuvwxyz"}"#);

    assert_eq!(got.account.as_deref(), Some("[redacted]"));
}
