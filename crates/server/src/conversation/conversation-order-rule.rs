use markhor_contract::conversation_marks::MovePlace;
use markhor_contract::ids::ConversationId;

use crate::op_error::OpError;

/* gap left between neighbours, so most moves write one row */
pub const ORDER_STEP: u64 = 1 << 20;

pub type RunChat = (ConversationId, Option<u64>);

/* the run with `moved` put beside `target` */
fn reordered(
    run: &[RunChat],
    moved: ConversationId,
    target: ConversationId,
    place: MovePlace,
) -> Result<Vec<RunChat>, OpError> {
    let Some(from) = run.iter().find(|(id, _)| *id == moved) else {
        return Err(OpError::invalid("moved chat is not in the run"));
    };
    let mut next: Vec<RunChat> = run.iter().filter(|(id, _)| *id != moved).cloned().collect();
    let Some(at) = next.iter().position(|(id, _)| *id == target) else {
        return Err(OpError::invalid("target chat is not in the run"));
    };

    next.insert(
        if place == MovePlace::Before {
            at
        } else {
            at + 1
        },
        *from,
    );

    Ok(next)
}

/* a rank strictly between the neighbours, if one is free */
fn between(low: Option<u64>, high: Option<u64>) -> Option<u64> {
    match (low, high) {
        (None, None) => Some(ORDER_STEP),
        (Some(low), None) => low.checked_add(ORDER_STEP),
        (None, Some(high)) => (high > 0).then_some(high / 2),
        (Some(low), Some(high)) => (high > low + 1).then_some(low + (high - low) / 2),
    }
}

/* chats whose rank changes: one when a gap fits, else the whole run */
pub fn plan_move(
    run: &[RunChat],
    moved: ConversationId,
    target: ConversationId,
    place: MovePlace,
) -> Result<Vec<(ConversationId, u64)>, OpError> {
    let next = reordered(run, moved, target, place)?;
    let at = next.iter().position(|(id, _)| *id == moved).unwrap_or(0);
    let others: Vec<Option<u64>> = next
        .iter()
        .filter(|(id, _)| *id != moved)
        .map(|(_, order)| *order)
        .collect();
    let settled =
        others.iter().all(Option::is_some) && others.windows(2).all(|pair| pair[0] < pair[1]);
    let single = settled
        .then(|| {
            let low = at.checked_sub(1).and_then(|i| next[i].1);
            let high = next.get(at + 1).and_then(|(_, order)| *order);

            between(low, high)
        })
        .flatten();

    if settled
        && next
            .iter()
            .map(|(id, _)| id)
            .eq(run.iter().map(|(id, _)| id))
    {
        return Ok(Vec::new());
    }

    if let Some(rank) = single {
        return Ok(vec![(moved, rank)]);
    }

    Ok(next
        .iter()
        .zip(1u64..)
        .map(|((id, old), place)| (*id, place * ORDER_STEP, *old))
        .filter(|(_, rank, old)| *old != Some(*rank))
        .map(|(id, rank, _)| (id, rank))
        .collect())
}

#[cfg(test)]
#[path = "conversation-order-rule-tests.rs"]
mod tests;
