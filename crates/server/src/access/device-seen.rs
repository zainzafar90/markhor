use std::path::Path;

use crate::access::device_store::change;

/* bounds how often a busy device rewrites the file */
const SEEN_EVERY_SECS: u64 = 60;

pub fn seen_is_stale(last_seen_unix: Option<u64>, now: u64) -> bool {
    last_seen_unix.is_none_or(|last| now.saturating_sub(last) >= SEEN_EVERY_SECS)
}

pub fn touch_last_seen(data_dir: &Path, device_id: &str, now: u64) -> Result<(), String> {
    change(data_dir, |file| {
        file.devices
            .iter_mut()
            .filter(|device| device.device_id == device_id)
            .for_each(|device| device.last_seen_unix = Some(now));

        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::device_store::{list_devices, mint_device};

    #[test]
    fn a_device_is_stale_when_never_seen_or_seen_a_minute_ago() {
        assert!(seen_is_stale(None, 100));
        assert!(seen_is_stale(Some(100), 160));
        assert!(!seen_is_stale(Some(100), 159));
        assert!(!seen_is_stale(Some(200), 100));
    }

    #[test]
    fn touching_sets_the_time_on_that_device_only() {
        let dir = tempfile::tempdir().unwrap();
        let phone = mint_device(dir.path(), "phone").unwrap();

        mint_device(dir.path(), "laptop").unwrap();
        touch_last_seen(dir.path(), &phone.device_id, 42).unwrap();

        let seen: Vec<Option<u64>> = list_devices(dir.path())
            .unwrap()
            .iter()
            .map(|device| device.last_seen_unix)
            .collect();

        assert_eq!(seen, vec![Some(42), None]);
    }
}
