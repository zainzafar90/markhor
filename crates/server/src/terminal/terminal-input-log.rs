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

/* a write the shell took only in part: the whole write and how far it got */
struct Partial {
    payload: Vec<u8>,
    taken: usize,
}

#[derive(Default)]
struct ClientLog {
    next: u64,
    partial: Option<Partial>,
}

/* per client, the next write number to type */
#[derive(Default)]
pub struct InputLog {
    clients: HashMap<String, ClientLog>,
}

impl InputLog {
    pub fn admit(&self, client: &str, seq: u64) -> Admit {
        let Some(next) = self.clients.get(client).map(|log| log.next) else {
            return self.admit_new(seq);
        };

        match seq.cmp(&next) {
            std::cmp::Ordering::Equal => Admit::Apply,
            std::cmp::Ordering::Less => Admit::Repeat { next_seq: next },
            std::cmp::Ordering::Greater => Admit::Gap { next_seq: next },
        }
    }

    fn admit_new(&self, seq: u64) -> Admit {
        if self.clients.len() >= MAX_CLIENTS {
            return Admit::TooManyClients;
        }

        match seq {
            0 => Admit::Apply,
            _ => Admit::Gap { next_seq: 0 },
        }
    }

    /* what is left of a write the shell took in part; None unless it is the same write */
    pub fn remainder<'a>(&self, client: &str, bytes: &'a [u8]) -> Option<&'a [u8]> {
        let Some(partial) = self
            .clients
            .get(client)
            .and_then(|log| log.partial.as_ref())
        else {
            return Some(bytes);
        };

        (partial.payload == bytes).then(|| &bytes[partial.taken..])
    }

    /* `count` bytes of `bytes` reached the shell; a retry skips them */
    pub fn took(&mut self, client: &str, bytes: &[u8], count: usize) {
        let log = self.clients.entry(client.to_owned()).or_default();
        let partial = log.partial.get_or_insert_with(|| Partial {
            payload: bytes.to_vec(),
            taken: 0,
        });

        partial.taken += count;
    }

    /* call once the bytes reached the shell */
    pub fn applied(&mut self, client: &str) {
        let log = self.clients.entry(client.to_owned()).or_default();

        log.next += 1;
        log.partial = None;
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
    fn a_retry_of_a_partly_taken_write_skips_what_the_shell_took() {
        let mut log = InputLog::default();
        let write = b"echo hi\n";

        log.took("phone", write, 5);

        assert_eq!(log.admit("phone", 0), Admit::Apply);
        assert_eq!(log.remainder("phone", write), Some(&b"hi\n"[..]));

        log.took("phone", write, 1);

        assert_eq!(log.remainder("phone", write), Some(&b"i\n"[..]));

        log.applied("phone");

        assert_eq!(log.remainder("phone", write), Some(&write[..]));
        assert_eq!(log.admit("phone", 1), Admit::Apply);
    }

    #[test]
    fn only_the_whole_original_write_may_be_retried() {
        let mut log = InputLog::default();

        log.took("phone", b"echo safe\n", 5);

        assert_eq!(log.remainder("phone", b"echo unsafe\n"), None);
        assert_eq!(log.remainder("phone", b"echo "), None);
        assert_eq!(log.remainder("phone", b"echo safe\n"), Some(&b"safe\n"[..]));
    }

    #[test]
    fn a_client_with_nothing_taken_gets_its_whole_write() {
        let log = InputLog::default();

        assert_eq!(log.remainder("phone", b"ls\n"), Some(&b"ls\n"[..]));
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
