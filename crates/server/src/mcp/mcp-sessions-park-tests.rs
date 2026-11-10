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

fn mint(sessions: &McpSessions, scope: McpScope) -> String {
    let seen = sessions.generation(scope.project_id);
    let attach = sessions.mint(scope, seen).unwrap().unwrap();

    attach.token.reveal().to_owned()
}

fn next_run(byte: u8) -> McpScope {
    McpScope {
        run_id: scope(byte).run_id,
        ..scope(1)
    }
}

#[test]
fn a_parked_token_survives_its_run_and_a_plain_token_does_not() {
    let sessions = open();
    let parked = mint(&sessions, scope(1));
    let plain = mint(&sessions, scope(2));

    sessions.park_chat(scope(1).conversation_id);
    sessions.revoke_run(scope(1).run_id);
    sessions.revoke_run(scope(2).run_id);

    assert_eq!(sessions.resolve(&parked), Some(scope(1)));
    assert_eq!(sessions.resolve(&plain), None);
}

#[test]
fn adopting_rebinds_the_parked_token_to_the_new_run_and_drops_the_minted_one() {
    let sessions = open();
    let parked = mint(&sessions, scope(1));
    sessions.park_chat(scope(1).conversation_id);
    sessions.revoke_run(scope(1).run_id);

    let next = next_run(9);
    let minted = mint(&sessions, next);

    assert!(sessions.adopt_parked(next.conversation_id, next.run_id, &minted));
    assert_eq!(sessions.resolve(&parked), Some(next));
    assert_eq!(sessions.resolve(&minted), None);
    assert!(!sessions.adopt_parked(next.conversation_id, next.run_id, &minted));
}

#[test]
fn adopting_never_crosses_chats_or_outlives_a_switch_off() {
    let sessions = open();
    let parked = mint(&sessions, scope(1));
    let minted = mint(&sessions, scope(3));

    sessions.park_chat(scope(1).conversation_id);

    assert!(!sessions.adopt_parked(scope(3).conversation_id, scope(3).run_id, &minted));
    assert_eq!(sessions.resolve(&minted), Some(scope(3)));

    let next = next_run(9);
    let again = mint(&sessions, next);

    sessions.revoke_project(scope(1).project_id);

    assert_eq!(sessions.resolve(&parked), None);
    assert!(!sessions.adopt_parked(next.conversation_id, next.run_id, &again));
}

#[test]
fn releasing_a_chat_revokes_its_parked_token_only() {
    let sessions = open();
    let parked = mint(&sessions, scope(1));
    sessions.park_chat(scope(1).conversation_id);

    let running = next_run(9);
    let live = mint(&sessions, running);

    sessions.revoke_parked(scope(1).conversation_id);

    assert_eq!(sessions.resolve(&parked), None);
    assert_eq!(sessions.resolve(&live), Some(running));
}
