use std::collections::HashMap;
use std::sync::Mutex;

use tokio::time::Instant;

use crate::access::rate_limit::{Admission, Bucket, admission, mutations};
use crate::sync::poison_lock::lock;

/* only owners spend it, so keys stay few; full buckets drop at the cap */
const MAX_KEYS: usize = 256;

/* one bucket per device, so one device cannot use up another's */
pub struct KeyedLimiter {
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl KeyedLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str) -> Admission {
        keyed_admission(&mut lock(&self.buckets), key, Instant::now())
    }
}

/* these routes spend a per-device bucket after the owner check */
pub fn is_device_admin(path: &str) -> bool {
    let inside = path.strip_prefix("/v1").unwrap_or(path);

    inside.starts_with("/devices/") || inside.starts_with("/terminals/devices/")
}

fn keyed_admission(buckets: &mut HashMap<String, Bucket>, key: &str, now: Instant) -> Admission {
    if buckets.len() >= MAX_KEYS && !buckets.contains_key(key) {
        buckets.retain(|_, bucket| {
            bucket.refill(now);

            bucket.tokens < bucket.capacity
        });
    }

    let bucket = buckets
        .entry(key.to_owned())
        .or_insert_with(|| mutations(now));

    admission(bucket, now)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn only_device_change_routes_skip_the_shared_limit() {
        assert!(is_device_admin("/v1/devices/abc/revoke"));
        assert!(is_device_admin("/v1/devices/pairing-links"));
        assert!(is_device_admin("/v1/terminals/devices/abc"));
        assert!(!is_device_admin("/v1/devices"));
        assert!(!is_device_admin("/v1/conversations"));
    }

    #[test]
    fn a_key_spends_only_its_own_bucket_and_full_ones_drop_at_the_cap() {
        let start = Instant::now();
        let mut buckets = HashMap::new();

        for _ in 0..120 {
            assert_eq!(
                keyed_admission(&mut buckets, "a", start),
                Admission::Allowed
            );
        }

        assert!(matches!(
            keyed_admission(&mut buckets, "a", start),
            Admission::Limited { .. }
        ));
        assert_eq!(
            keyed_admission(&mut buckets, "b", start),
            Admission::Allowed
        );

        for index in 0..MAX_KEYS {
            keyed_admission(&mut buckets, &format!("k{index}"), start);
        }

        keyed_admission(&mut buckets, "new", start + Duration::from_secs(600));

        assert_eq!(buckets.len(), 1);
    }
}
