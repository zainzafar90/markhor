use std::collections::HashMap;

pub const MAX_CLIENTS: usize = 16;
const MAX_CLIENT_ID: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum Admit {
    Apply,
    /* typed already; the retry is a no-op */
    Repeat { next_seq: u64 },
    Gap { next_seq: u64 },
    TooManyClients,
}

/* per client, the next write number to type */
#[derive(Default)]
pub struct InputLog {
    next: HashMap<String, u64>,
}

impl InputLog {
    pub fn admit(&self, client: &str, seq: u64) -> Admit {
        let Some(next) = self.next.get(client).copied() else {
            return self.admit_new(seq);
        };

        match seq.cmp(&next) {
            std::cmp::Ordering::Equal => Admit::Apply,
            std::cmp::Ordering::Less => Admit::Repeat { next_seq: next },
            std::cmp::Ordering::Greater => Admit::Gap { next_seq: next },
        }
    }

    fn admit_new(&self, seq: u64) -> Admit {
        if self.next.len() >= MAX_CLIENTS {
            return Admit::TooManyClients;
        }

        match seq {
            0 => Admit::Apply,
            _ => Admit::Gap { next_seq: 0 },
        }
    }

    /* call once the bytes reached the shell */
    pub fn applied(&mut self, client: &str) {
        *self.next.entry(client.to_owned()).or_insert(0) += 1;
    }
}

pub fn valid_client_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_CLIENT_ID
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_write_of_a_client_applies_and_a_retry_of_it_does_not() {
        let mut log = InputLog::default();

        assert_eq!(log.admit("phone", 0), Admit::Apply);

        log.applied("phone");

        assert_eq!(log.admit("phone", 0), Admit::Repeat { next_seq: 1 });
        assert_eq!(log.admit("phone", 1), Admit::Apply);
    }

    #[test]
    fn two_clients_count_their_writes_apart() {
        let mut log = InputLog::default();

        log.admit("a", 0);
        log.applied("a");

        assert_eq!(log.admit("b", 0), Admit::Apply);
    }

    #[test]
    fn a_skipped_number_is_a_gap_so_nothing_is_typed_out_of_order() {
        let log = InputLog::default();

        assert_eq!(log.admit("phone", 3), Admit::Gap { next_seq: 0 });
    }

    #[test]
    fn a_write_that_failed_is_not_counted_so_its_retry_applies() {
        let log = InputLog::default();

        assert_eq!(log.admit("phone", 0), Admit::Apply);
        assert_eq!(log.admit("phone", 0), Admit::Apply);
    }

    #[test]
    fn a_seventeenth_client_is_refused_rather_than_evicting_another() {
        let mut log = InputLog::default();

        for client in 0..MAX_CLIENTS {
            let name = format!("c{client}");

            assert_eq!(log.admit(&name, 0), Admit::Apply);
            log.applied(&name);
        }

        assert_eq!(log.admit("late", 0), Admit::TooManyClients);
        assert_eq!(log.admit("c0", 1), Admit::Apply);
    }

    #[test]
    fn client_ids_are_short_and_plain() {
        assert!(valid_client_id("01920000-0000-7000-8000-00000000d201"));
        assert!(!valid_client_id(""));
        assert!(!valid_client_id("has space"));
        assert!(!valid_client_id("semi;colon"));
        assert!(!valid_client_id(&"a".repeat(65)));
    }
}
