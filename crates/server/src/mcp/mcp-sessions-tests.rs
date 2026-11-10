#![allow(clippy::unwrap_used)]

use uuid::Uuid;

use super::*;

fn scope(byte: u8) -> McpScope {
    McpScope {
        conversation_id: ConversationId(Uuid::from_bytes([byte; 16])),
        run_id: RunId(Uuid::from_bytes([byte; 16])),
        project_id: ProjectId(Uuid::from_bytes([byte; 16])),
        generation: 0,
        session: 0,
    }
}

fn open() -> McpSessions {
    let sessions = McpSessions::default();

    sessions.open("127.0.0.1:4321".parse().unwrap());

    sessions
}

#[test]
fn nothing_is_minted_before_the_listener_is_open() {
    let sessions = McpSessions::default();

    assert!(
        sessions
            .mint(scope(1), sessions.generation(scope(1).project_id))
            .unwrap()
            .is_none()
    );
    assert_eq!(sessions.live_tokens(), 0);
}

#[test]
fn a_minted_token_names_its_chat_and_run_and_nothing_else() {
    let sessions = open();
    let attach = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();

    assert_eq!(sessions.resolve(attach.token.reveal()), Some(scope(1)));
    assert_eq!(sessions.resolve("zmcp_guess"), None);
    assert_eq!(attach.url, "http://127.0.0.1:4321/mcp");
}

#[test]
fn every_process_gets_its_own_token() {
    let sessions = open();
    let first = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();
    let second = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();

    assert_ne!(first.token.reveal(), second.token.reveal());
    assert!(first.token.reveal().starts_with("zmcp_"));
}

#[test]
fn a_token_is_dead_once_its_run_is_revoked() {
    let sessions = open();
    let ended = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();
    let other = sessions
        .mint(scope(2), sessions.generation(scope(2).project_id))
        .unwrap()
        .unwrap();

    sessions.revoke_run(scope(1).run_id);

    assert_eq!(sessions.resolve(ended.token.reveal()), None);
    assert_eq!(sessions.resolve(other.token.reveal()), Some(scope(2)));
}

#[test]
fn revoking_a_chat_kills_all_its_tokens() {
    let sessions = open();
    let token = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();

    sessions.revoke_chat(scope(1).conversation_id);

    assert_eq!(sessions.resolve(token.token.reveal()), None);
}

#[test]
fn a_mint_that_began_before_a_switch_off_gets_no_token() {
    let sessions = open();
    let began = sessions.generation(scope(1).project_id);

    sessions.revoke_project(scope(1).project_id);

    assert!(sessions.mint(scope(1), began).unwrap().is_none());
    assert_eq!(sessions.live_tokens(), 0);
    assert!(
        sessions
            .mint(scope(1), sessions.generation(scope(1).project_id))
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_scope_from_before_a_switch_off_is_never_current_again() {
    let sessions = open();
    let before = McpScope {
        generation: sessions.generation(scope(1).project_id),
        session: 0,
        ..scope(1)
    };

    assert!(sessions.is_current(before));

    sessions.revoke_project(scope(1).project_id);

    assert!(!sessions.is_current(before));
    assert!(sessions.is_current(McpScope {
        generation: sessions.generation(scope(1).project_id),
        session: 0,
        ..scope(1)
    }));
}

#[test]
fn another_projects_switch_off_does_not_stop_this_projects_mint() {
    let sessions = open();
    let began = sessions.generation(scope(1).project_id);

    sessions.revoke_project(scope(2).project_id);

    assert!(sessions.mint(scope(1), began).unwrap().is_some());
}

#[test]
fn only_a_hash_of_the_token_is_stored() {
    let sessions = open();
    let attach = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();
    let kept: Vec<String> = lock(&sessions.inner.sessions).keys().cloned().collect();

    assert_eq!(kept.len(), 1);
    assert!(!kept[0].contains(attach.token.reveal()));
    assert_eq!(kept[0], sha256_hex(attach.token.reveal()));
}

#[test]
fn minting_a_token_takes_under_two_milliseconds_on_average() {
    let sessions = open();
    let started = std::time::Instant::now();

    for _ in 0..200 {
        sessions
            .mint(scope(1), sessions.generation(scope(1).project_id))
            .unwrap()
            .unwrap();
    }

    assert!(started.elapsed() / 200 < std::time::Duration::from_millis(2));
}

#[test]
fn each_initialize_starts_a_new_session_on_the_same_token() {
    let sessions = open();
    let attach = sessions
        .mint(scope(1), sessions.generation(scope(1).project_id))
        .unwrap()
        .unwrap();
    let token = attach.token.reveal();
    let before = sessions.resolve(token).unwrap();
    let first = sessions.begin_session(token).unwrap();

    assert_eq!(sessions.resolve(token).unwrap(), first);
    assert_ne!(before.session, first.session);
    assert_ne!(
        first.session,
        sessions.begin_session(token).unwrap().session
    );
    assert!(sessions.begin_session("zmcp_unknown").is_none());
}
