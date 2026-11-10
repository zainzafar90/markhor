use std::collections::HashMap;
use std::sync::Mutex;

use crate::access::proof_verify::PROOF_SKEW_SECS;
use crate::sync::poison_lock::lock;

const RECENT_CAPACITY: usize = 20_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Admission {
    Fresh,
    Replayed,
    Full,
}

/* memory only; skew bounds replays after restart */
#[derive(Default)]
pub struct RecentProofs {
    seen: Mutex<HashMap<(String, String), u64>>,
}

impl RecentProofs {
    pub fn admit(&self, device_id: &str, jti: &str, iat: u64, now_unix: u64) -> Admission {
        let mut seen = lock(&self.seen);
        let entry = (device_id.to_owned(), jti.to_owned());

        if seen.contains_key(&entry) {
            return Admission::Replayed;
        }

        if seen.len() >= RECENT_CAPACITY {
            seen.retain(|_, seen_iat| !expired(*seen_iat, now_unix));
        }

        if seen.len() >= RECENT_CAPACITY {
            return Admission::Full;
        }

        seen.insert(entry, iat);

        Admission::Fresh
    }
}

/* past the skew, the time check refuses it */
fn expired(iat: u64, now_unix: u64) -> bool {
    iat.saturating_add(PROOF_SKEW_SECS) < now_unix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proof_is_admitted_once_per_device() {
        let recent = RecentProofs::default();

        assert_eq!(recent.admit("a", "jti-1", 100, 100), Admission::Fresh);
        assert_eq!(recent.admit("a", "jti-1", 100, 101), Admission::Replayed);
        assert_eq!(recent.admit("b", "jti-1", 100, 101), Admission::Fresh);
    }

    #[test]
    fn a_full_set_drops_only_expired_proofs_then_refuses() {
        let recent = RecentProofs::default();

        for index in 0..RECENT_CAPACITY {
            assert_eq!(
                recent.admit("a", &index.to_string(), 100, 100),
                Admission::Fresh
            );
        }

        assert_eq!(recent.admit("a", "next", 100, 100), Admission::Full);
        assert_eq!(recent.admit("a", "0", 100, 100), Admission::Replayed);

        let later = 100 + PROOF_SKEW_SECS + 1;

        assert_eq!(recent.admit("a", "next", later, later), Admission::Fresh);
        assert_eq!(recent.admit("a", "next", later, later), Admission::Replayed);
    }
}
