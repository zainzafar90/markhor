use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::timeline::{TimelineTurns, TurnGroup};
use rusqlite::{Connection, params};

use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;

/* 6 px per slot on a very tall screen */
pub const MAX_SLOTS: u32 = 400;

const TURNS_SQL: &str = "SELECT b.ordinal, EXISTS (SELECT 1 FROM message_bookmarks m
        WHERE m.conversation_id = b.conversation_id AND m.block_id = b.block_id)
    FROM blocks b WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND b.rewind_id IS NULL
    ORDER BY b.ordinal";

/* a user message's ordinal and whether it is bookmarked */
pub type Turn = (u64, bool);

pub fn parse_slots(slots: Option<u32>) -> Result<usize, OpError> {
    match slots {
        Some(slots) if (1..=MAX_SLOTS).contains(&slots) => Ok(slots as usize),
        _ => Err(OpError::invalid("slots must be 1 to 400")),
    }
}

/* consecutive turns share a slot once they outnumber slots */
pub fn group_turns(turns: &[Turn], slots: usize) -> Vec<TurnGroup> {
    let size = turns.len().div_ceil(slots.max(1)).max(1);

    turns
        .chunks(size)
        .filter_map(|chunk| {
            chunk.first().map(|&(ordinal, _)| TurnGroup {
                ordinal,
                turns: chunk.len() as u32,
                bookmarked: chunk.iter().any(|&(_, bookmarked)| bookmarked),
            })
        })
        .collect()
}

/* one chat's turn list, read from memory when its open view read it before */
pub async fn read_turns(
    store: &Store,
    conversation_id: ConversationId,
    slots: usize,
) -> Result<TimelineTurns, OpError> {
    let environment_id = store.meta().environment_id;
    let cache = store.turn_cache();

    if let Some(turns) = cache.read(conversation_id, |turns| {
        summarize(environment_id, turns, slots)
    }) {
        return Ok(turns);
    }

    let epoch = cache.epoch(conversation_id);
    let turns = store
        .read(move |conn| {
            ensure_conversation(conn, conversation_id)?;

            read_turn_rows(conn, conversation_id)
        })
        .await?;
    let summary = summarize(environment_id, &turns, slots);

    cache.fill(conversation_id, turns, epoch);

    Ok(summary)
}

fn read_turn_rows(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<Turn>, OpError> {
    let mut statement = conn.prepare_cached(TURNS_SQL)?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, bool>(1)?))
    })?;
    let mut turns = Vec::new();

    for row in rows {
        let (ordinal, bookmarked) = row?;

        turns.push((to_u64(ordinal)?, bookmarked));
    }

    Ok(turns)
}

fn summarize(environment_id: EnvironmentId, turns: &[Turn], slots: usize) -> TimelineTurns {
    TimelineTurns {
        environment_id,
        turns: turns.len() as u64,
        last_ordinal: turns.last().map_or(0, |&(ordinal, _)| ordinal),
        groups: group_turns(turns, slots),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(ordinals: &[u64]) -> Vec<Turn> {
        ordinals.iter().map(|&ordinal| (ordinal, false)).collect()
    }

    fn starts(groups: &[TurnGroup]) -> Vec<(u64, u32)> {
        groups
            .iter()
            .map(|group| (group.ordinal, group.turns))
            .collect()
    }

    #[test]
    fn few_turns_keep_one_slot_each() {
        assert_eq!(
            starts(&group_turns(&plain(&[1, 5, 9]), 10)),
            [(1, 1), (5, 1), (9, 1)]
        );
    }

    #[test]
    fn many_turns_never_exceed_the_slot_count() {
        let ordinals: Vec<u64> = (0..25_000).map(|turn| turn * 2 + 1).collect();
        let groups = group_turns(&plain(&ordinals), 133);
        let total: u32 = groups.iter().map(|group| group.turns).sum();

        assert!(groups.len() <= 133);
        assert_eq!(total, 25_000);
        assert_eq!(groups[0].ordinal, 1);
        assert_eq!(groups[1].ordinal, ordinals[188]);
    }

    #[test]
    fn a_group_is_bookmarked_when_any_of_its_turns_is() {
        let turns = [(1, false), (3, true), (5, false), (7, false)];
        let flags: Vec<bool> = group_turns(&turns, 2)
            .iter()
            .map(|group| group.bookmarked)
            .collect();

        assert_eq!(flags, [true, false]);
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
