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

fn sends(session: &Arc<Session>, rounds: usize, saved: &Saved) {
    for _ in 0..rounds {
        let Ok(ctx) = open(session.clone(), CHAT) else {
            continue;
        };
        let Ok((record, generation)) = ctx.stored(command("kept")) else {
            continue;
        };

        if matches!(session.outbox.add(record.clone(), generation), Ok(true)) {
            saved
                .lock()
                .unwrap()
                .push((record.command.command_id, record.pairing_id));
            session.wake_delivery();
        }
    }
}

/* the saved half of a new chat: the intent must outlive any pairing change */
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

/* the sends that survive are the ones under the pairing that is current at the end */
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
        let session = session_with(&Gate::holding(&paired), &dir, Some(paired));
        let saved: Saved = Arc::default();
        let (run, kept) = (session.clone(), saved.clone());

        finishes("mixed pairing changes", move || {
            let jobs: [Box<dyn Fn() + Send + Sync>; 6] = [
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
