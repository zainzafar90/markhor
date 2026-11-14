use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};

use crate::agent_process::Carry;
use crate::parked_observe::observe_parked;
use crate::parked_roster::roster_of;

const ROOT: &str = include_str!("../tests/fixtures/t3/background-after-root.jsonl");
const NESTED: &str = include_str!("../tests/fixtures/t3/nested-subagents.jsonl");

/* what each frame told: snapshot and awake flip */
type Told = (Option<usize>, Option<bool>);

fn replay(carry: &mut Carry, capture: &str) -> Vec<Told> {
    capture
        .lines()
        .map(|line| {
            let seen = observe_parked(carry, line);

            (seen.tasks.map(|tasks| tasks.len()), seen.awake)
        })
        .collect()
}

#[test]
fn a_background_command_is_listed_until_the_empty_snapshot() {
    let mut carry = Carry::default();
    let mut rosters = Vec::new();

    for line in ROOT.lines() {
        observe_parked(&mut carry, line);
        rosters.push(carry.roster.clone());
    }

    let command = BackgroundTask {
        id: "bc9gkn8ei".to_owned(),
        kind: BackgroundTaskKind::Command,
        description: "sleep 25 && echo L2_BG_DONE".to_owned(),
    };

    assert!(rosters[..3].iter().all(Vec::is_empty));
    assert_eq!(rosters[3], vec![command.clone()]);
    assert_eq!(rosters[6], vec![command]);
    assert!(rosters[7].is_empty() && rosters[8].is_empty());
}

#[test]
fn agent_tasks_come_and_go_with_each_snapshot() {
    let mut carry = Carry::default();
    let told = replay(&mut carry, NESTED);
    let snapshots: Vec<usize> = told.iter().filter_map(|(tasks, _)| *tasks).collect();

    assert_eq!(snapshots, [1, 2, 1, 0]);
    assert!(carry.roster.is_empty());
}

#[test]
fn a_snapshot_names_each_agent_task_as_an_agent() {
    let mut carry = Carry::default();

    for line in NESTED.lines().take(4) {
        observe_parked(&mut carry, line);
    }

    assert_eq!(
        carry.roster,
        vec![BackgroundTask {
            id: "a5d7d869cbb05c754".to_owned(),
            kind: BackgroundTaskKind::Agent,
            description: "Background child subagent".to_owned(),
        }]
    );
}

#[test]
fn a_self_wake_turns_awake_on_at_init_and_off_at_its_result() {
    let mut carry = Carry::default();
    let wake: Vec<&str> = NESTED.lines().skip(27).collect();
    let told: Vec<Told> = wake
        .iter()
        .map(|line| {
            let seen = observe_parked(&mut carry, line);

            (seen.tasks.map(|tasks| tasks.len()), seen.awake)
        })
        .collect();

    assert_eq!(
        told.iter().map(|(_, awake)| *awake).collect::<Vec<_>>(),
        [Some(true), None, Some(false)]
    );
    assert!(!carry.wake_open);
}

#[test]
fn an_unknown_task_kind_is_a_command_and_a_missing_id_gets_a_stand_in() {
    let tasks = serde_json::from_str::<Vec<serde_json::Value>>(
        r#"[{"task_type":"local_workflow","description":"flow"},{"task_id":"x","description":"d"}]"#,
    )
    .unwrap();
    let roster = roster_of(&tasks);

    assert_eq!(roster[0].id, "task-0");
    assert!(
        roster
            .iter()
            .all(|task| task.kind == BackgroundTaskKind::Command)
    );
    assert_eq!(roster[1].id, "x");
}

#[test]
fn a_snapshot_keeps_the_process_busy_and_an_empty_one_does_not() {
    let mut carry = Carry::default();

    for line in ROOT.lines().take(4) {
        observe_parked(&mut carry, line);
    }

    carry.wake_open = false;

    assert!(carry.busy());

    for line in ROOT.lines().skip(4) {
        observe_parked(&mut carry, line);
    }

    carry.wake_open = false;

    assert!(!carry.busy());
}
