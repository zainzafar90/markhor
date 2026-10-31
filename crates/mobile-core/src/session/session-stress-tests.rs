use std::sync::{Arc, Mutex};

use markhor_contract::ids::{CommandId, ConversationId, EnvironmentId};

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::CreateFail;
use crate::session::session_core::Session;
use crate::session::session_lock_order_tests::{finishes, on_runtime};
use crate::session::session_pairing_kit::{Gate, old_pairing, session_with};
use crate::session::session_unpair_tests::fresh_pairing;

type Saved = Arc<Mutex<Vec<(CommandId, String)>>>;

fn claims(session: &Arc<Session>, rounds: usize) {
    for _ in 0..rounds {
        let (pairing, http) = fresh_pairing();

        let _ = session.adopt(&pairing, http);
    }
}

fn stale_401s(session: &Arc<Session>, rounds: usize) {
    for _ in 0..rounds {
        let stale = session.lock().epoch.saturating_sub(1);

        session.unpaired_if(stale);
    }
}

fn resumes(session: &Arc<Session>, rounds: usize) {
    for _ in 0..rounds {
        session.resume();
    }
}

fn unpairs(session: &Arc<Session>, rounds: usize) {
    for _ in 0..rounds {
        let _ = session.forget();

        claims(session, 1);
    }
}

fn save_one(session: &Arc<Session>, saved: &Saved) -> bool {
    let Ok(ctx) = open(session.clone(), CHAT) else {
        return false;
    };

    let Ok((record, generation)) = ctx.stored(command("kept")) else {
        return false;
    };

    if !matches!(session.outbox.add(record.clone(), generation), Ok(true)) {
        return false;
    }

    saved
        .lock()
        .unwrap()
        .push((record.command.command_id, record.pairing_id));

    session.wake_delivery();

    true
}

fn sends(session: &Arc<Session>, rounds: usize, saved: &Saved) {
    let mut tries = 0;

    while tries < rounds || (saved.lock().unwrap().is_empty() && tries < rounds * 100) {
        tries += 1;

        if !save_one(session, saved) {
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }
}

fn stale_client_401s(other: &Arc<Session>, rounds: usize) {
    for _ in 0..rounds {
        let epoch = other.lock().epoch;

        assert!(!other.unpaired_if(epoch), "an old credential's 401 wiped");
    }
}

fn fresh_chats(session: &Arc<Session>, saved: &Saved, rounds: usize) {
    for _ in 0..rounds {
        let input = NewChat::parse(None, AgentKind::Claude, "first".into(), Vec::new());

        session.lock().environment_id = Some(EnvironmentId::new_v7());

        let (Ok(input), Ok(facts)) = (input, session.pairing_facts()) else {
            continue;
        };

        let ids = (ConversationId::new_v7(), CommandId::new_v7());

        if let Ok(record) = session.save_intent(&input, ids, &facts) {
            saved
                .lock()
                .unwrap()
                .push((record.command.command_id, record.pairing_id.clone()));

            session.settle_failed_create(&record, &CreateFail::Stale);
        }
    }
}

fn assert_none_lost(session: &Session, saved: &Saved) {
    let current = session
        .lock()
        .pairing
        .as_ref()
        .map(|each| each.pairing_id.clone());

    let held = session.outbox.pending(ORIGIN).unwrap();

    assert!(!saved.lock().unwrap().is_empty(), "the run saved nothing");

    for (command, pairing_id) in saved.lock().unwrap().iter() {
        if Some(pairing_id) == current.as_ref() {
            assert!(
                held.iter().any(|each| each.command.command_id == *command),
                "a send under the surviving pairing was lost"
            );
        }
    }
}

#[test]
fn mixed_pairing_changes_lose_no_send_and_never_hang() {
    on_runtime(3, rounds);
}

fn rounds() {
    for _ in 0..4 {
        let dir = tempfile::tempdir().unwrap();
        let paired = old_pairing();
        let vault = Gate::holding(&paired);
        let session = session_with(&vault, &dir, Some(paired.clone()));
        let mut gone = paired;

        gone.credential_id = "credential-the-vault-no-longer-holds".into();

        let other = session_with(&vault, &dir, Some(gone));
        let saved: Saved = Arc::default();
        let (run, kept, second) = (session.clone(), saved.clone(), other);

        finishes("mixed pairing changes", move || {
            let jobs: [Box<dyn Fn() + Send + Sync>; 7] = [
                Box::new({
                    let s = run.clone();
                    move || claims(&s, 12)
                }),
                Box::new({
                    let s = run.clone();
                    move || stale_401s(&s, 50)
                }),
                Box::new({
                    let s = run.clone();
                    move || resumes(&s, 12)
                }),
                Box::new({
                    let s = run.clone();
                    move || unpairs(&s, 3)
                }),
                Box::new({
                    let s = run.clone();
                    let k = kept.clone();
                    move || sends(&s, 40, &k)
                }),
                Box::new({
                    let s = run.clone();
                    let k = kept.clone();
                    move || fresh_chats(&s, &k, 20)
                }),
                Box::new({
                    let s = second.clone();
                    move || stale_client_401s(&s, 50)
                }),
            ];

            std::thread::scope(|scope| {
                jobs.iter().for_each(|job| {
                    scope.spawn(job);
                });
            });
        });

        assert_none_lost(&session, &saved);
    }
}
