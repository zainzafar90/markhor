use std::sync::{Mutex, MutexGuard};

use zenro_contract::ids::ConversationId;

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

#[derive(Default)]
struct Inner {
    /* bumped by every change; a read that began earlier must not fill */
    epoch: u64,
    /* least recently opened first */
    chats: Vec<(ConversationId, Vec<Turn>)>,
}

#[derive(Default)]
pub struct TurnCache {
    inner: Mutex<Inner>,
}

impl TurnCache {
    pub fn epoch(&self) -> u64 {
        self.lock().epoch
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

    /* false when a change landed since `epoch` was read */
    pub fn fill(&self, chat: ConversationId, mut turns: Vec<Turn>, epoch: u64) -> bool {
        let mut inner = self.lock();

        if inner.epoch != epoch {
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

        inner.epoch += 1;

        for change in changes {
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
            inner.epoch += 1;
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
