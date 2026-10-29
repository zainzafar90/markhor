use std::path::PathBuf;

use tokio::sync::{oneshot, watch};
use zenro_contract::ids::ConversationId;

use super::Previews;
use crate::preview::listener_check::{ListenerCheck, system_reader};
use crate::preview::registry_types::Entry;
use crate::preview::slot::{Limits, SlotShared};

struct ListenerHeld(Option<oneshot::Sender<()>>);

impl Drop for ListenerHeld {
    fn drop(&mut self) {
        let _ = self.0.take().unwrap().send(());
    }
}

#[tokio::test]
async fn close_waits_for_the_listener_task_to_drop_its_resources() {
    let (_shutdown, signal) = watch::channel(false);
    let previews = Previews::new(None, PathBuf::new(), Limits::default(), signal);
    let chat = ConversationId::new_v7();
    let shared = SlotShared::new(
        0,
        41000,
        "127.0.0.1:5173".parse().unwrap(),
        Limits::default(),
        ListenerCheck::new(0, String::new(), system_reader),
    );
    let (drop_signal, mut dropped) = oneshot::channel();
    let (ready, started) = oneshot::channel();
    let serve = tokio::spawn(async move {
        let _listener = ListenerHeld(Some(drop_signal));

        ready.send(()).unwrap();
        std::future::pending::<()>().await;
    });

    started.await.unwrap();
    previews.inner.table.lock().await[0] = Some(Entry {
        chat,
        label: "dev".into(),
        pid: 0,
        started: String::new(),
        shared,
        serve,
    });

    assert!(previews.close(chat, 0, None).await);
    assert_eq!(dropped.try_recv(), Ok(()));
    assert!(previews.list(chat).await.is_empty());
}
