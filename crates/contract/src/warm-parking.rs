use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use tokio::sync::mpsc;

use crate::adapter::AdapterEvent;
use crate::ids::ConversationId;

struct Slot<T> {
    generation: u64,
    parked: T,
}

struct Slots<T> {
    next: u64,
    by_chat: HashMap<ConversationId, Slot<T>>,
}

/* dropping a parked agent must end it */
pub struct Parking<T> {
    slots: Mutex<Slots<T>>,
}

impl<T> Default for Parking<T> {
    fn default() -> Self {
        Self {
            slots: Mutex::new(Slots {
                next: 1,
                by_chat: HashMap::new(),
            }),
        }
    }
}

impl<T> Parking<T> {
    /* the generation names this exact instance */
    pub fn park(&self, conversation_id: ConversationId, parked: T) -> u64 {
        let (generation, previous) = {
            let mut slots = self.lock();
            let generation = slots.next;

            slots.next += 1;

            let slot = Slot { generation, parked };

            (generation, slots.by_chat.insert(conversation_id, slot))
        };

        drop(previous);

        generation
    }

    /* parked before Ended: the next turn may follow */
    pub async fn park_and_report(
        &self,
        conversation_id: ConversationId,
        parked: T,
        events: &mpsc::Sender<AdapterEvent>,
        end: AdapterEvent,
    ) -> bool {
        let generation = self.park(conversation_id, parked);

        for event in [AdapterEvent::Parked, end] {
            if events.send(event).await.is_err() {
                drop(self.take_parked(conversation_id, generation));

                return false;
            }
        }

        true
    }

    pub fn take(&self, conversation_id: ConversationId) -> Option<T> {
        self.lock()
            .by_chat
            .remove(&conversation_id)
            .map(|slot| slot.parked)
    }

    /* never a newer instance of the chat */
    pub fn take_parked(&self, conversation_id: ConversationId, generation: u64) -> Option<T> {
        let mut slots = self.lock();
        let ours = slots
            .by_chat
            .get(&conversation_id)
            .is_some_and(|slot| slot.generation == generation);

        match ours {
            true => slots
                .by_chat
                .remove(&conversation_id)
                .map(|slot| slot.parked),
            false => None,
        }
    }

    pub fn release(&self, conversation_id: ConversationId) {
        drop(self.take(conversation_id));
    }

    pub fn inspect<R>(
        &self,
        conversation_id: ConversationId,
        look: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        self.lock()
            .by_chat
            .get_mut(&conversation_id)
            .map(|slot| look(&mut slot.parked))
    }

    /* drops the dead, lists the live */
    pub fn live(&self, mut alive: impl FnMut(&mut T) -> bool) -> Vec<ConversationId> {
        let dead: Vec<Slot<T>> = {
            let mut slots = self.lock();
            let gone: Vec<ConversationId> = slots
                .by_chat
                .iter_mut()
                .filter_map(|(id, slot)| (!alive(&mut slot.parked)).then_some(*id))
                .collect();

            gone.iter()
                .filter_map(|id| slots.by_chat.remove(id))
                .collect()
        };

        drop(dead);

        self.lock().by_chat.keys().copied().collect()
    }

    fn lock(&self) -> MutexGuard<'_, Slots<T>> {
        match self.slots.lock() {
            Ok(slots) => slots,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_agent_is_no_longer_parked() {
        let parking = Parking::default();
        let id = ConversationId::new_v7();

        parking.park(id, 1);

        assert_eq!(parking.take(id), Some(1));
        assert_eq!(parking.take(id), None);
    }

    #[test]
    fn live_drops_dead_agents_and_keeps_the_rest() {
        let parking = Parking::default();
        let [alive, dead] = [ConversationId::new_v7(), ConversationId::new_v7()];

        parking.park(alive, true);
        parking.park(dead, false);

        assert_eq!(parking.live(|parked| *parked), vec![alive]);
        assert_eq!(parking.take(dead), None);
    }

    #[tokio::test]
    async fn a_closed_receiver_unparks_and_ends_that_exact_agent() {
        let parking = Parking::default();
        let id = ConversationId::new_v7();
        let (events, receiver) = mpsc::channel(4);
        let ended = AdapterEvent::Ended {
            status: crate::adapter::TurnEndStatus::Completed,
            error: None,
        };

        drop(receiver);

        assert!(!parking.park_and_report(id, "agent", &events, ended).await);
        assert_eq!(parking.take(id), None);
    }

    #[test]
    fn taking_an_old_generation_leaves_the_newer_instance_parked() {
        let parking = Parking::default();
        let id = ConversationId::new_v7();
        let old = parking.park(id, "old");

        assert_eq!(parking.take(id), Some("old"));

        let new = parking.park(id, "new");

        assert_ne!(old, new);
        assert_eq!(parking.take_parked(id, old), None);
        assert_eq!(parking.take_parked(id, new), Some("new"));
    }
}
