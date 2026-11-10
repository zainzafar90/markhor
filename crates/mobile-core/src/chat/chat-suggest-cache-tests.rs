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
