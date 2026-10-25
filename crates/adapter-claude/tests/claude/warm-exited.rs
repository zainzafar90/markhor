use crate::fake_claude::{fake, fast_timeouts, group_gone};
use crate::warm::{next_turn, parked_then_completed, run, spawns, warm_request};

#[tokio::test]
async fn a_parked_process_that_exited_is_never_reused_even_before_warm_chats_prunes_it() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;

    let pid = fake.logged_pid("pid");

    unsafe { libc::kill(pid, libc::SIGKILL) };

    assert!(group_gone(pid).await, "killed process survived");

    let (_, events) = run(&adapter, next_turn(&first, "After exit")).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2);
}
