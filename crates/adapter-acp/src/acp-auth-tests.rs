use std::path::Path;

use markhor_contract::acp_agent::AcpAgentId;

use super::*;

fn method(name: &str, terminal_args: Option<&[&str]>) -> AuthMethod {
    AuthMethod {
        terminal_env: Ok(Vec::new()),
        id: "m".to_owned(),
        name: name.to_owned(),
        terminal_args: terminal_args.map(|args| args.iter().map(|arg| (*arg).to_owned()).collect()),
    }
}

#[test]
fn the_message_starts_with_the_sign_in_line_and_lists_each_method() {
    let text = sign_in_message(
        "Hermes",
        Path::new("/usr/bin/hermes"),
        &[
            method("Log in", Some(&["auth", "login"])),
            method("API key", None),
        ],
    );

    assert_eq!(
        text,
        "Sign in to Hermes.\n- Log in: run `/usr/bin/hermes auth login` in a terminal\n- API key: sign in with the agent's own CLI"
    );
}

#[test]
fn an_agent_with_no_methods_still_says_which_agent_needs_a_sign_in() {
    assert_eq!(
        sign_in_message("Gemini", Path::new("/g"), &[]),
        "Sign in to Gemini."
    );
}

#[test]
fn agent_supplied_names_cannot_carry_control_characters_into_the_chat() {
    let text = sign_in_message("G\x1b[2J", Path::new("/g"), &[method("a\nb", None)]);

    assert!(!text.contains('\x1b'));
    assert_eq!(text.lines().count(), 2);
}

#[test]
fn antigravity_sends_the_person_to_the_agents_page_not_a_cli() {
    let id = AcpAgentId::parse("antigravity").unwrap();
    let text = sign_in_text(
        &id,
        "Antigravity",
        Path::new("/a"),
        &[method("Google", None)],
    );

    assert_eq!(text, "Sign in to Antigravity from the Agents page.");
}

#[test]
fn other_agents_keep_the_method_list() {
    let id = AcpAgentId::parse("hermes").unwrap();
    let text = sign_in_text(&id, "Hermes", Path::new("/h"), &[method("Key", None)]);

    assert!(text.contains("sign in with the agent's own CLI"), "{text}");
}
