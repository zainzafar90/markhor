use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarmCap {
    Two,
    Five,
    Unlimited,
}

impl WarmCap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Two => "two",
            Self::Five => "five",
            Self::Unlimited => "unlimited",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Two, Self::Five, Self::Unlimited]
            .into_iter()
            .find(|cap| cap.as_str() == text)
    }

    /* None: no limit */
    pub fn limit(self) -> Option<usize> {
        match self {
            Self::Two => Some(2),
            Self::Five => Some(5),
            Self::Unlimited => None,
        }
    }
}

/* one per server */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarmChatsSettings {
    pub enabled: bool,
    pub cap: WarmCap,
}

impl Default for WarmChatsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cap: WarmCap::Two,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarmChatsReply {
    pub environment_id: EnvironmentId,
    pub enabled: bool,
    pub cap: WarmCap,
    pub idle_minutes: u64,
    /* chats whose agent is parked now */
    pub warm: Vec<ConversationId>,
}

/* dropping a parked agent must end it */
pub struct Parking<T> {
    slots: Mutex<HashMap<ConversationId, T>>,
}

impl<T> Default for Parking<T> {
    fn default() -> Self {
        Self {
            slots: Mutex::new(HashMap::new()),
        }
    }
}

impl<T> Parking<T> {
    pub fn park(&self, conversation_id: ConversationId, parked: T) {
        let replaced = self.lock().insert(conversation_id, parked);

        drop(replaced);
    }

    pub fn take(&self, conversation_id: ConversationId) -> Option<T> {
        self.lock().remove(&conversation_id)
    }

    pub fn release(&self, conversation_id: ConversationId) {
        drop(self.take(conversation_id));
    }

    /* drops the dead, lists the live */
    pub fn live(&self, mut alive: impl FnMut(&mut T) -> bool) -> Vec<ConversationId> {
        let dead: Vec<T> = {
            let mut slots = self.lock();
            let gone: Vec<ConversationId> = slots
                .iter_mut()
                .filter_map(|(id, parked)| (!alive(parked)).then_some(*id))
                .collect();

            gone.iter().filter_map(|id| slots.remove(id)).collect()
        };

        drop(dead);

        self.lock().keys().copied().collect()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<ConversationId, T>> {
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

    #[test]
    fn caps_parse_back_and_name_their_limit() {
        for cap in [WarmCap::Two, WarmCap::Five, WarmCap::Unlimited] {
            assert_eq!(WarmCap::parse(cap.as_str()), Some(cap));
        }

        assert_eq!(WarmCap::Five.limit(), Some(5));
        assert_eq!(WarmCap::Unlimited.limit(), None);
        assert_eq!(WarmCap::parse("3"), None);
    }
}
