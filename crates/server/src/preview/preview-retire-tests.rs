use std::path::PathBuf;
use std::task::Poll;

use markhor_contract::ids::ConversationId;
use tokio::sync::{oneshot, watch};

use super::Previews;
use crate::preview::listener_check::{ListenerCheck, system_reader};
use crate::preview::registry_types::Entry;
use crate::preview::scan::Found;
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

async fn cancelled_retirement_blocks_reopening(close_all: bool) {
    let (_shutdown, signal) = watch::channel(false);
    let previews = Previews::new(
        Some("127.0.0.1".parse().unwrap()),
        PathBuf::new(),
        Limits::default(),
        signal,
    );
    let chat = ConversationId::new_v7();
    let shared = SlotShared::new(
        0,
        41000,
        "127.0.0.1:5173".parse().unwrap(),
        Limits::default(),
        ListenerCheck::new(u32::MAX, String::new(), system_reader),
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
        pid: u32::MAX,
        started: String::new(),
        shared,
        serve,
    });

    {
        let closing = async {
            if close_all {
                previews.close_all().await;
            } else {
                assert!(previews.close(chat, 0, None).await);
            }
        };
        let mut closing = std::pin::pin!(closing);

        assert!(
            std::future::poll_fn(|cx| Poll::Ready(closing.as_mut().poll(cx)))
                .await
                .is_pending()
        );
    }

    assert!(previews.inner.table.lock().await[0].is_some());
    assert_eq!(dropped.try_recv(), Err(oneshot::error::TryRecvError::Empty));

    {
        let reopening = previews.open(
            chat,
            Found {
                addr: "127.0.0.1:5173".parse().unwrap(),
                pid: u32::MAX,
                label: "dev",
            },
        );
        let mut reopening = std::pin::pin!(reopening);

        assert!(
            std::future::poll_fn(|cx| Poll::Ready(reopening.as_mut().poll(cx)))
                .await
                .is_pending()
        );
    }

    dropped.await.unwrap();
    previews.close_all().await;

    assert!(previews.list(chat).await.is_empty());
}

#[tokio::test]
async fn cancelled_close_blocks_reopening_until_the_listener_is_gone() {
    cancelled_retirement_blocks_reopening(false).await;
}

#[tokio::test]
async fn cancelled_close_all_blocks_reopening_until_the_listener_is_gone() {
    cancelled_retirement_blocks_reopening(true).await;
}
