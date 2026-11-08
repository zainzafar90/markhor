use std::sync::{Mutex, MutexGuard};

use markhor_contract::ids::ConversationId;

use crate::timeline::turns::Turn;

/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/LiveStreamBudget.ts */
/* owner-set cap on retained bytes, not chats */
pub const TURN_CACHE_BYTES: usize = 32 * 1024 * 1024;

/* a chat id and its list header */
const ENTRY_BYTES: usize = size_of::<ConversationId>() + size_of::<Vec<Turn>>();

/* a committed change to one chat's user turns */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnChange {
    Appended(ConversationId, u64),
    Bookmarked(ConversationId, u64, bool),
    Dropped(ConversationId),
}

/* stripes share epochs; clashes only cost a fill */
const STRIPES: usize = 64;

type Chats = Vec<(ConversationId, Vec<Turn>)>;

struct Inner {
    /* bumped per change; earlier reads must not fill */
    epochs: [u64; STRIPES],
    /* least recently opened first */
    chats: Chats,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            epochs: [0; STRIPES],
            chats: Vec::new(),
        }
    }
}

fn entry_bytes(turns: &Vec<Turn>) -> usize {
    ENTRY_BYTES + turns.capacity() * size_of::<Turn>()
}

fn held_bytes(chats: &Chats) -> usize {
    chats.iter().map(|(_, turns)| entry_bytes(turns)).sum()
}

/* oldest opened goes first; the newest always stays */
fn evict_past(chats: &mut Chats, cap_bytes: usize) {
    while chats.len() > 1 && held_bytes(chats) > cap_bytes {
        chats.remove(0);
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

pub struct TurnCache {
    inner: Mutex<Inner>,
    cap_bytes: usize,
}

impl Default for TurnCache {
    fn default() -> Self {
        Self::with_cap_bytes(TURN_CACHE_BYTES)
    }
}

impl TurnCache {
    pub fn with_cap_bytes(cap_bytes: usize) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            cap_bytes,
        }
    }

    pub fn epoch(&self, chat: ConversationId) -> u64 {
        self.lock().epochs[stripe(chat)]
    }

    /* a hit marks chat most recently opened */
    pub fn read<R>(&self, chat: ConversationId, view: impl FnOnce(&[Turn]) -> R) -> Option<R> {
        let mut inner = self.lock();
        let index = inner.chats.iter().position(|(id, _)| *id == chat)?;
        let entry = inner.chats.remove(index);
        let result = view(&entry.1);

        inner.chats.push(entry);

        Some(result)
    }

    /* false when a change landed since `epoch` read */
    pub fn fill(&self, chat: ConversationId, mut turns: Vec<Turn>, epoch: u64) -> bool {
        let mut inner = self.lock();

        if inner.epochs[stripe(chat)] != epoch {
            return false;
        }

        inner.chats.retain(|(id, _)| *id != chat);
        turns.shrink_to_fit();

        if entry_bytes(&turns) > self.cap_bytes {
            return true;
        }

        inner.chats.push((chat, turns));
        evict_past(&mut inner.chats, self.cap_bytes);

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

        evict_past(&mut inner.chats, self.cap_bytes);
    }

    #[cfg(test)]
    pub fn holds(&self, chat: ConversationId) -> bool {
        self.lock().chats.iter().any(|(id, _)| *id == chat)
    }

    /* panic mid-update leaves lists unproven; they go */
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

fn apply_one(chats: &mut Chats, change: &TurnChange) {
    match *change {
        TurnChange::Appended(chat, ordinal) => append(chats, chat, ordinal),
        TurnChange::Bookmarked(chat, ordinal, on) => mark(chats, chat, ordinal, on),
        TurnChange::Dropped(chat) => chats.retain(|(id, _)| *id != chat),
    }
}

/* ordinal not above the last is no append */
fn append(chats: &mut Chats, chat: ConversationId, ordinal: u64) {
    let Some((_, turns)) = chats.iter_mut().find(|(id, _)| *id == chat) else {
        return;
    };

    match turns.last() {
        Some(&(last, _)) if ordinal < last => chats.retain(|(id, _)| *id != chat),
        Some(&(last, _)) if ordinal == last => {}
        _ => turns.push((ordinal, false)),
    }
}

/* mark on missing turn: list is wrong */
fn mark(chats: &mut Chats, chat: ConversationId, ordinal: u64, on: bool) {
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
