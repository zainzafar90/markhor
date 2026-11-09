use std::collections::HashSet;

/* at most one worker per chat and pairing generation */
#[derive(Default)]
pub struct Deliveries {
    generation: Option<u64>,
    workers: HashSet<String>,
    rewake: HashSet<String>,
}

impl Deliveries {
    /* true: the caller starts the chat's worker */
    pub fn claim(&mut self, pairing_gen: u64, chat: &str) -> bool {
        if self.generation != Some(pairing_gen) {
            self.clear();
            self.generation = Some(pairing_gen);
        }

        self.workers.insert(chat.to_owned())
    }

    /* idle check shares claim's lock; no wake missed */
    pub fn release_if(
        &mut self,
        pairing_gen: u64,
        chat: &str,
        idle: impl FnOnce() -> bool,
    ) -> bool {
        if self.generation != Some(pairing_gen) || !self.workers.contains(chat) {
            return true;
        }

        let done = idle();

        if done {
            self.workers.remove(chat);
        }

        done
    }

    pub fn remember_wake(&mut self, chat: &str) {
        self.rewake.insert(chat.to_owned());
    }

    /* true once per remembered wake */
    pub fn take_rewake(&mut self, chat: &str) -> bool {
        self.rewake.remove(chat)
    }

    pub fn clear(&mut self) {
        self.generation = None;
        self.workers.clear();
        self.rewake.clear();
    }
}
