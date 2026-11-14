use markhor_contract::background_task::{BackgroundTaskKind, MAX_LISTED_TASKS};

use super::*;

fn task(id: &str) -> BackgroundTask {
    BackgroundTask {
        id: id.to_owned(),
        kind: BackgroundTaskKind::Command,
        description: format!("job {id}"),
    }
}

fn chat() -> ConversationId {
    ConversationId::new_v7()
}

#[test]
fn a_list_replaces_the_one_before_and_one_update_goes_out() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());

    tasks.set_tasks(id, Harness::Claude, vec![task("a")]);
    tasks.set_tasks(id, Harness::Claude, vec![task("a"), task("b")]);

    assert_eq!(tasks.snapshot(id).0.len(), 2);
    assert_eq!(updates.try_recv().unwrap().total, 1);
    assert_eq!(updates.try_recv().unwrap().total, 2);
    assert!(updates.try_recv().is_err());
}

#[test]
fn the_same_list_again_announces_nothing() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());

    tasks.set_tasks(id, Harness::Claude, vec![task("a")]);
    updates.try_recv().unwrap();
    tasks.set_tasks(id, Harness::Claude, vec![task("a")]);
    tasks.set_awake(id, Harness::Claude, false);

    assert!(updates.try_recv().is_err());
}

#[test]
fn an_empty_list_for_an_unknown_chat_announces_nothing() {
    let tasks = BackgroundTasks::default();
    let mut updates = tasks.subscribe();

    tasks.set_tasks(chat(), Harness::Codex, Vec::new());

    assert!(updates.try_recv().is_err());
}

#[test]
fn clearing_empties_the_list_and_awake_and_tells_listeners() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());

    tasks.set_tasks(id, Harness::Claude, vec![task("a")]);
    tasks.set_awake(id, Harness::Claude, true);
    tasks.clear(id);

    assert_eq!(tasks.snapshot(id), (Vec::new(), false));

    let last = std::iter::from_fn(|| updates.try_recv().ok())
        .last()
        .unwrap();

    assert_eq!((last.awake, last.total), (false, 0));
}

#[test]
fn clearing_a_quiet_chat_announces_nothing() {
    let tasks = BackgroundTasks::default();
    let mut updates = tasks.subscribe();

    tasks.clear(chat());

    assert!(updates.try_recv().is_err());
}

#[test]
fn an_awake_chat_with_no_tasks_is_remembered_until_it_sleeps() {
    let tasks = BackgroundTasks::default();
    let id = chat();

    tasks.set_awake(id, Harness::Claude, true);

    assert_eq!(tasks.snapshot(id), (Vec::new(), true));

    tasks.set_awake(id, Harness::Claude, false);

    assert_eq!(tasks.snapshot(id), (Vec::new(), false));
}

#[test]
fn a_switched_off_agent_keeps_no_list_but_still_wakes() {
    let tasks = BackgroundTasks::new(ShowBackgroundTasks {
        codex: false,
        ..ShowBackgroundTasks::default()
    });
    let (codex, claude) = (chat(), chat());

    tasks.set_tasks(codex, Harness::Codex, vec![task("a")]);
    tasks.set_awake(codex, Harness::Codex, true);
    tasks.set_tasks(claude, Harness::Claude, vec![task("b")]);

    assert_eq!(tasks.snapshot(codex), (Vec::new(), true));
    assert_eq!(tasks.snapshot(claude).0.len(), 1);
}

#[test]
fn switching_an_agent_off_drops_its_lists_and_tells_listeners() {
    let tasks = BackgroundTasks::default();
    let (id, other) = (chat(), chat());

    tasks.set_tasks(id, Harness::Opencode, vec![task("a")]);
    tasks.set_tasks(other, Harness::Claude, vec![task("b")]);

    let mut updates = tasks.subscribe();

    tasks.set_shown(ShowBackgroundTasks {
        opencode: false,
        ..ShowBackgroundTasks::default()
    });

    assert!(tasks.snapshot(id).0.is_empty());
    assert_eq!(tasks.snapshot(other).0.len(), 1);
    assert_eq!(updates.try_recv().unwrap().conversation_id, id);
    assert!(updates.try_recv().is_err());
}

#[test]
fn more_than_twenty_tasks_are_kept_whole_and_the_update_lists_twenty() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());
    let many: Vec<BackgroundTask> = (0..25).map(|n| task(&n.to_string())).collect();

    tasks.set_tasks(id, Harness::Claude, many);

    let update = updates.try_recv().unwrap();

    assert_eq!(tasks.snapshot(id).0.len(), 25);
    assert_eq!(update.tasks.len(), MAX_LISTED_TASKS);
    assert_eq!(update.total, 25);
}

#[test]
fn a_wakeup_is_listed_last_and_announced_once_per_change() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());
    let due = now_ms() + 60_000;

    tasks.set_tasks(id, Harness::Claude, vec![task("a")]);
    tasks.set_wakeup(id, Harness::Claude, Some(due));
    tasks.set_wakeup(id, Harness::Claude, Some(due));

    let listed = tasks.snapshot(id).0;

    assert_eq!(listed.len(), 2);
    assert_eq!(
        listed[1].id,
        markhor_contract::background_task::WAKEUP_TASK_ID
    );
    assert_eq!(updates.try_recv().unwrap().total, 1);
    assert_eq!(updates.try_recv().unwrap().total, 2);
    assert!(updates.try_recv().is_err());
}

#[test]
fn a_wakeup_alone_keeps_the_chat_known_and_clearing_it_empties_the_list() {
    let tasks = BackgroundTasks::default();
    let (id, mut updates) = (chat(), tasks.subscribe());

    tasks.set_wakeup(id, Harness::Claude, Some(now_ms() + 60_000));
    assert_eq!(updates.try_recv().unwrap().total, 1);

    tasks.set_wakeup(id, Harness::Claude, None);
    assert_eq!(updates.try_recv().unwrap().total, 0);
    assert_eq!(tasks.wakeup(id), None);
}

#[test]
fn a_wakeup_past_its_grace_is_not_listed_and_a_hidden_agent_lists_none() {
    let tasks = BackgroundTasks::default();
    let id = chat();

    tasks.set_wakeup(id, Harness::Claude, Some(1));
    assert!(tasks.snapshot(id).0.is_empty());

    tasks.set_wakeup(id, Harness::Claude, Some(now_ms() + 60_000));
    tasks.set_shown(ShowBackgroundTasks {
        claude: false,
        ..ShowBackgroundTasks::default()
    });

    assert!(tasks.snapshot(id).0.is_empty());
    assert!(tasks.wakeup(id).is_some(), "the reaper still needs it");
}
