use std::sync::{Mutex, MutexGuard};

use markhor_contract::ids::ConversationId;

use crate::timeline::turns::Turn;

/* chats whose turn list is kept; owner-set cap, 16 B per turn */
pub const TURN_CACHE_CHATS: usize = 50;

/* a committed change to one chat's user turns */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnChange {
    Appended(ConversationId, u64),
    Bookmarked(ConversationId, u64, bool),
    Dropped(ConversationId),
}

/* chats share epochs by stripe; a clash only costs a fill */
const STRIPES: usize = 64;

struct Inner {
    /* bumped by every change to a chat in the stripe; an earlier read must not fill */
    epochs: [u64; STRIPES],
    /* least recently opened first */
    chats: Vec<(ConversationId, Vec<Turn>)>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            epochs: [0; STRIPES],
            chats: Vec::new(),
        }
    }
}

fn stripe(chat: ConversationId) -> usize {
    (chat.0.as_u128() % STRIPES as u128) as usize
}

fn change_chat(change: &TurnChange) -> ConversationId {
    match *change {
        TurnChange::Appended(chat, _)
        | TurnChange::Bookmarked(chat, _, _)
        | TurnChange::Dropped(chat) => chat,
    }
}

#[derive(Default)]
pub struct TurnCache {
    inner: Mutex<Inner>,
}

impl TurnCache {
    pub fn epoch(&self, chat: ConversationId) -> u64 {
        self.lock().epochs[stripe(chat)]
    }

    /* a hit also marks the chat as the most recently opened */
    pub fn read<R>(&self, chat: ConversationId, view: impl FnOnce(&[Turn]) -> R) -> Option<R> {
        let mut inner = self.lock();
        let index = inner.chats.iter().position(|(id, _)| *id == chat)?;
        let entry = inner.chats.remove(index);
        let result = view(&entry.1);

        inner.chats.push(entry);

        Some(result)
    }

    /* false when a change to this chat landed since `epoch` was read */
    pub fn fill(&self, chat: ConversationId, mut turns: Vec<Turn>, epoch: u64) -> bool {
        let mut inner = self.lock();

        if inner.epochs[stripe(chat)] != epoch {
            return false;
        }

        inner.chats.retain(|(id, _)| *id != chat);

        if inner.chats.len() >= TURN_CACHE_CHATS {
            inner.chats.remove(0);
        }

        turns.shrink_to_fit();
        inner.chats.push((chat, turns));

        true
    }

    pub fn apply(&self, changes: &[TurnChange]) {
        if changes.is_empty() {
            return;
        }

        let mut inner = self.lock();

        for change in changes {
            inner.epochs[stripe(change_chat(change))] += 1;
            apply_one(&mut inner.chats, change);
        }
    }

    #[cfg(test)]
    pub fn holds(&self, chat: ConversationId) -> bool {
        self.lock().chats.iter().any(|(id, _)| *id == chat)
    }

    /* a panic mid-update leaves the lists unproven, so they go */
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|poisoned| {
            let mut inner = poisoned.into_inner();

            inner.chats.clear();
            inner.epochs.iter_mut().for_each(|epoch| *epoch += 1);
            self.inner.clear_poison();

            inner
        })
    }
}

fn apply_one(chats: &mut Vec<(ConversationId, Vec<Turn>)>, change: &TurnChange) {
    match *change {
        TurnChange::Appended(chat, ordinal) => append(chats, chat, ordinal),
        TurnChange::Bookmarked(chat, ordinal, on) => mark(chats, chat, ordinal, on),
        TurnChange::Dropped(chat) => chats.retain(|(id, _)| *id != chat),
    }
}

/* an ordinal at or below the last one is not an append */
fn append(chats: &mut Vec<(ConversationId, Vec<Turn>)>, chat: ConversationId, ordinal: u64) {
    let Some((_, turns)) = chats.iter_mut().find(|(id, _)| *id == chat) else {
        return;
    };

    match turns.last() {
        Some(&(last, _)) if ordinal < last => chats.retain(|(id, _)| *id != chat),
        Some(&(last, _)) if ordinal == last => {}
        _ => turns.push((ordinal, false)),
    }
}

/* a mark on a turn the list lacks means the list is wrong */
fn mark(
    chats: &mut Vec<(ConversationId, Vec<Turn>)>,
    chat: ConversationId,
    ordinal: u64,
    on: bool,
) {
    let Some((_, turns)) = chats.iter_mut().find(|(id, _)| *id == chat) else {
        return;
    };

    match turns.binary_search_by_key(&ordinal, |&(turn, _)| turn) {
        Ok(index) => turns[index].1 = on,
        Err(_) => chats.retain(|(id, _)| *id != chat),
    }
}

#[cfg(test)]
#[path = "timeline-turn-cache-tests.rs"]
mod tests;
