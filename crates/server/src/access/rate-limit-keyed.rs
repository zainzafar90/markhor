use std::collections::HashMap;
use std::sync::Mutex;

use tokio::time::Instant;

use crate::access::rate_limit::{Admission, Bucket, admission, mutations};
use crate::sync::poison_lock::lock;

/* only owners spend; full buckets drop at cap */
const MAX_KEYS: usize = 256;

/* one bucket per device, so none starves another */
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

/* routes spend per-device bucket after owner check */
pub fn is_device_admin(path: &str) -> bool {
    let inside = path.strip_prefix("/v1").unwrap_or(path);

    inside.starts_with("/devices/") || inside.starts_with("/terminals/devices/")
}

/* beats are frequent; spend a per-device bucket */
pub fn is_presence(path: &str) -> bool {
    path.strip_prefix("/v1").unwrap_or(path) == "/push/presence"
}

/* an open page renews; never starves sends */
pub fn is_page_renew(path: &str) -> bool {
    let inside = path.strip_prefix("/v1").unwrap_or(path);

    inside.starts_with("/pages/") && inside.ends_with("/renew")
}

/* chunks have their own upload budget */
pub fn is_chunk_upload(path: &str) -> bool {
    let inside = path.strip_prefix("/v1").unwrap_or(path);

    (inside.starts_with("/attachments/") && inside.ends_with("/content"))
        || inside.starts_with("/transfers/") && inside.contains("/target-file/")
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
    fn presence_and_chunk_paths_are_told_apart() {
        assert!(is_presence("/v1/push/presence"));
        assert!(!is_presence("/v1/push/subscriptions"));
        assert!(is_chunk_upload("/v1/attachments/a/content"));
        assert!(is_chunk_upload("/v1/transfers/t/target-file/f"));
        assert!(!is_chunk_upload("/v1/attachments/a/remove"));
        assert!(is_page_renew("/v1/pages/abc/renew"));
        assert!(!is_page_renew("/v1/conversations/c/pages"));
        assert!(!is_page_renew("/v1/pages/abc"));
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
