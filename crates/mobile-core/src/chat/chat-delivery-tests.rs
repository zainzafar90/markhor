use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::chat::chat_delivery_kit::{command, down, exhaust, rig, rig_listening};
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_traits::ClientListener;
use crate::wire::wire_request::Reply;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

async fn pause(seconds: u64) {
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}

#[tokio::test(start_paused = true)]
async fn unpairing_stops_an_old_retry_before_its_next_attempt() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(2).await;

    let before = rig.posts();

    assert!(before >= 1);
    rig.session.forget().unwrap();
    exhaust().await;

    assert_eq!(rig.posts(), before);
}

#[tokio::test(start_paused = true)]
async fn a_changed_origin_stops_delivery_even_without_a_new_generation() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(2).await;

    let before = rig.posts();

    rig.session.lock().pairing.as_mut().unwrap().origin = "https://other.test".into();
    exhaust().await;

    assert_eq!(rig.posts(), before);
}

#[tokio::test(start_paused = true)]
async fn a_new_pairing_never_receives_an_old_retry() {
    let rig = rig(|_, _| down());

    rig.ctx.queue_pending(command("old")).unwrap();
    pause(2).await;

    let newer = Stub::new(|_, _| down());
    let seen = std::sync::Arc::clone(&newer.seen);

    rig.session
        .install(Some(std::sync::Arc::new(Transport::Stub(newer))));
    rig.session.lock().pairing_gen += 1;
    exhaust().await;

    assert!(seen.lock().unwrap().is_empty());
}

struct Scopes(Mutex<Sender<ChangeScope>>);

impl ClientListener for Scopes {
    fn on_change(&self, scope: ChangeScope) {
        self.0.lock().unwrap().send(scope).unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn a_refused_plain_send_held_for_the_user_notifies_the_inbox() {
    let (sender, receiver) = channel();
    let rig = rig_listening(
        |_, _| {
            Ok(Reply {
                status: 403,
                body: include_str!("../../../contract/fixtures/reply-error-hub-only.json")
                    .to_owned(),
                retry_after_ms: None,
            })
        },
        Arc::new(Scopes(Mutex::new(sender))),
    );

    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(2).await;

    let seen = tokio::task::spawn_blocking(move || {
        std::iter::from_fn(|| receiver.recv_timeout(Duration::from_millis(300)).ok())
            .collect::<Vec<_>>()
    })
    .await
    .unwrap();

    assert!(
        seen.contains(&ChangeScope::Inbox),
        "{seen:?} {}",
        rig.posts()
    );
}

#[tokio::test(start_paused = true)]
async fn a_declined_401_backs_off_instead_of_spinning() {
    let rig = rig(|_, _| crate::wire::wire_stub::gone(401));

    rig.session.vault.as_ref().unwrap().clear().unwrap();
    rig.ctx.queue_pending(command("hi")).unwrap();
    pause(4).await;

    assert!(rig.posts() <= 2);
}
