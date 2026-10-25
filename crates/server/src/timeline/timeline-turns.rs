use rusqlite::params;
use zenro_contract::ids::ConversationId;
use zenro_contract::timeline::{TimelineTurns, TurnGroup};

use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;

/* 6 px per slot on a very tall screen */
pub const MAX_SLOTS: u32 = 400;

const TURNS_SQL: &str = "SELECT ordinal FROM blocks
    WHERE conversation_id = ?1 AND kind = 'user_text' ORDER BY ordinal";

pub fn parse_slots(slots: Option<u32>) -> Result<usize, OpError> {
    match slots {
        Some(slots) if (1..=MAX_SLOTS).contains(&slots) => Ok(slots as usize),
        _ => Err(OpError::invalid("slots must be 1 to 400")),
    }
}

/* consecutive turns share a slot once they outnumber slots */
pub fn group_turns(ordinals: &[u64], slots: usize) -> Vec<TurnGroup> {
    let size = ordinals.len().div_ceil(slots.max(1)).max(1);

    ordinals
        .chunks(size)
        .filter_map(|chunk| {
            chunk.first().map(|&ordinal| TurnGroup {
                ordinal,
                turns: chunk.len() as u32,
            })
        })
        .collect()
}

pub async fn read_turns(
    store: &Store,
    conversation_id: ConversationId,
    slots: usize,
) -> Result<TimelineTurns, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            ensure_conversation(conn, conversation_id)?;

            let mut statement = conn.prepare_cached(TURNS_SQL)?;
            let rows = statement.query_map(params![conversation_id.to_string()], |row| {
                row.get::<_, i64>(0)
            })?;
            let mut ordinals = Vec::new();

            for row in rows {
                ordinals.push(to_u64(row?)?);
            }

            Ok(TimelineTurns {
                environment_id: meta.environment_id,
                turns: ordinals.len() as u64,
                last_ordinal: ordinals.last().copied().unwrap_or(0),
                groups: group_turns(&ordinals, slots),
            })
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts(groups: &[TurnGroup]) -> Vec<(u64, u32)> {
        groups
            .iter()
            .map(|group| (group.ordinal, group.turns))
            .collect()
    }

    #[test]
    fn few_turns_keep_one_slot_each() {
        assert_eq!(
            starts(&group_turns(&[1, 5, 9], 10)),
            [(1, 1), (5, 1), (9, 1)]
        );
    }

    #[test]
    fn many_turns_never_exceed_the_slot_count() {
        let ordinals: Vec<u64> = (0..25_000).map(|turn| turn * 2 + 1).collect();
        let groups = group_turns(&ordinals, 133);
        let total: u32 = groups.iter().map(|group| group.turns).sum();

        assert!(groups.len() <= 133);
        assert_eq!(total, 25_000);
        assert_eq!(groups[0].ordinal, 1);
        assert_eq!(groups[1].ordinal, ordinals[188]);
    }

    #[test]
    fn no_turns_make_no_groups() {
        assert!(group_turns(&[], 50).is_empty());
    }

    #[test]
    fn slots_outside_one_to_four_hundred_are_rejected() {
        assert!(parse_slots(None).is_err());
        assert!(parse_slots(Some(0)).is_err());
        assert!(parse_slots(Some(401)).is_err());
        assert_eq!(parse_slots(Some(400)).unwrap(), 400);
    }
}
