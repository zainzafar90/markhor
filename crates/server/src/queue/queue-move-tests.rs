use super::*;

fn ids() -> [CommandId; 3] {
    [
        CommandId::new_v7(),
        CommandId::new_v7(),
        CommandId::new_v7(),
    ]
}

fn places(ids: &[CommandId; 3]) -> Vec<Place> {
    ids.iter()
        .zip([(4, 10), (5, 12), (7, 13)])
        .map(|(id, (queue_position, ordinal))| Place {
            command_id: *id,
            queue_position,
            ordinal,
        })
        .collect()
}

#[test]
fn moving_up_puts_it_before_its_target() {
    let [a, b, c] = ids();

    assert_eq!(reordered(&[a, b, c], c, Some(b)), Some(vec![a, c, b]));
    assert_eq!(reordered(&[a, b, c], a, None), Some(vec![b, c, a]));
}

#[test]
fn a_target_outside_the_queue_moves_nothing() {
    let [a, b, c] = ids();

    assert_eq!(reordered(&[a, b], a, Some(c)), None);
}

#[test]
fn moving_before_itself_or_its_successor_keeps_the_order() {
    let [a, b, c] = ids();
    let all = vec![a, b, c];

    assert_eq!(reordered(&all, b, Some(b)), Some(all.clone()));
    assert_eq!(reordered(&all, b, Some(c)), Some(all));
}

#[test]
fn moves_reuse_the_old_slots_and_skip_unchanged_messages() {
    let all = ids();
    let [a, b, c] = all;
    let moves = planned_moves(&places(&all), &[a, c, b]);

    assert_eq!(
        moves,
        vec![
            QueueMove {
                command_id: c,
                queue_position: 5,
                ordinal: 12
            },
            QueueMove {
                command_id: b,
                queue_position: 7,
                ordinal: 13
            },
        ]
    );
    assert!(planned_moves(&places(&all), &[a, b, c]).is_empty());
}
