use super::*;

fn key(context: &str) -> Key {
    ("chat".to_owned(), 1, context.to_owned())
}

#[test]
fn a_held_value_serves_only_its_own_context() {
    let slot: Slot<u8> = Slot::new();

    slot.put(key("claude/a"), Arc::new(7));

    assert_eq!(slot.get(&key("claude/a")).as_deref(), Some(&7));
    assert!(slot.get(&key("codex/a")).is_none(), "agent switch");
    assert!(slot.get(&key("claude/b")).is_none(), "folder switch");
}

#[tokio::test]
async fn simultaneous_loads_share_one_fetch() {
    let slot: Slot<u8> = Slot::new();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let fetch = || async {
        calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        tokio::task::yield_now().await;

        Ok::<u8, ()>(1)
    };
    let (a, b, c) = tokio::join!(
        slot.load(|| key("x"), fetch),
        slot.load(|| key("x"), fetch),
        slot.load(|| key("x"), fetch)
    );

    assert!(a.is_ok() && b.is_ok() && c.is_ok());
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_result_for_a_changed_context_is_not_kept() {
    let slot: Slot<u8> = Slot::new();
    let flip = std::sync::atomic::AtomicBool::new(false);
    let now = || {
        key(if flip.load(std::sync::atomic::Ordering::SeqCst) {
            "b"
        } else {
            "a"
        })
    };
    let fetch = || async {
        flip.store(true, std::sync::atomic::Ordering::SeqCst);

        Ok::<u8, ()>(2)
    };

    assert!(slot.load(now, fetch).await.is_ok());
    assert!(slot.get(&key("a")).is_none());
    assert!(slot.get(&key("b")).is_none());
}
