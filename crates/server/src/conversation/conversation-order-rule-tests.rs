use markhor_contract::conversation_marks::MovePlace::{After, Before};
use markhor_contract::ids::ConversationId;
use uuid::Uuid;

use super::{ORDER_STEP, plan_move};

fn chats(orders: &[Option<u64>]) -> Vec<(ConversationId, Option<u64>)> {
    orders
        .iter()
        .map(|order| (ConversationId(Uuid::new_v4()), *order))
        .collect()
}

#[test]
fn a_gap_between_ranked_neighbours_writes_one_row() {
    let run = chats(&[Some(100), Some(200), Some(300)]);
    let plan = plan_move(&run, run[2].0, run[0].0, After).unwrap();

    assert_eq!(plan, vec![(run[2].0, 150)]);
}

#[test]
fn moving_to_either_end_steps_past_the_neighbour() {
    let run = chats(&[Some(100), Some(200)]);

    assert_eq!(
        plan_move(&run, run[1].0, run[0].0, Before).unwrap(),
        vec![(run[1].0, 50)]
    );
    assert_eq!(
        plan_move(&run, run[0].0, run[1].0, After).unwrap(),
        vec![(run[0].0, 200 + ORDER_STEP)]
    );
}

#[test]
fn unranked_chats_make_the_whole_run_ranked_in_shown_order() {
    let run = chats(&[None, None, None]);
    let plan = plan_move(&run, run[2].0, run[0].0, Before).unwrap();

    assert_eq!(
        plan,
        vec![
            (run[2].0, ORDER_STEP),
            (run[0].0, 2 * ORDER_STEP),
            (run[1].0, 3 * ORDER_STEP)
        ]
    );
}

#[test]
fn no_free_gap_renumbers_only_the_ranks_that_change() {
    let run = chats(&[Some(ORDER_STEP), Some(ORDER_STEP + 1), Some(3 * ORDER_STEP)]);
    let plan = plan_move(&run, run[2].0, run[0].0, After).unwrap();

    assert_eq!(
        plan,
        vec![(run[2].0, 2 * ORDER_STEP), (run[1].0, 3 * ORDER_STEP)]
    );
}

#[test]
fn a_move_that_changes_nothing_writes_nothing() {
    let run = chats(&[Some(100), Some(200)]);

    assert!(
        plan_move(&run, run[0].0, run[1].0, Before)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_chat_outside_the_run_is_refused() {
    let run = chats(&[Some(100)]);
    let stranger = ConversationId(Uuid::new_v4());

    assert!(plan_move(&run, stranger, run[0].0, Before).is_err());
    assert!(plan_move(&run, run[0].0, stranger, Before).is_err());
}
