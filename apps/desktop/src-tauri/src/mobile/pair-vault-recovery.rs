use crate::mobile::state::Pairing;

pub const CORRUPT_MARKER: &str = "vault-corrupt";

pub fn is_corrupt(error: &str) -> bool {
    error.contains(CORRUPT_MARKER)
}

/* storage must hold a record and read it back before any claim */
pub fn prepare_storage(
    read: impl FnOnce() -> Result<Option<Pairing>, String>,
    reset: impl FnOnce() -> Result<(), String>,
    probe: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    match read() {
        Ok(_) => {}
        Err(error) if is_corrupt(&error) => {
            log::warn!("saved pairing is unreadable; wiping it");
            reset()?;
        }
        Err(error) => return Err(error),
    }

    probe()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn corrupt() -> String {
        format!("keystore read failed: {CORRUPT_MARKER}: bad tag")
    }

    #[test]
    fn a_corrupt_record_is_wiped_then_storage_is_probed() {
        let wiped = Cell::new(false);
        let probed = Cell::new(false);

        let result = prepare_storage(
            || Err(corrupt()),
            || {
                wiped.set(true);
                Ok(())
            },
            || {
                assert!(wiped.get());
                probed.set(true);
                Ok(())
            },
        );

        assert!(result.is_ok());
        assert!(probed.get());
    }

    #[test]
    fn a_transient_read_failure_never_wipes_or_claims() {
        let result = prepare_storage(
            || Err("keystore read failed: busy".to_owned()),
            || panic!("must not wipe"),
            || panic!("must not probe"),
        );

        assert_eq!(result, Err("keystore read failed: busy".to_owned()));
    }

    #[test]
    fn a_failed_wipe_or_probe_blocks_the_claim() {
        let wipe = prepare_storage(|| Err(corrupt()), || Err("wipe".to_owned()), || Ok(()));
        let probe = prepare_storage(|| Ok(None), || Ok(()), || Err("key unusable".to_owned()));

        assert_eq!(wipe, Err("wipe".to_owned()));
        assert_eq!(probe, Err("key unusable".to_owned()));
    }

    #[test]
    fn a_healthy_store_is_only_probed() {
        let result = prepare_storage(|| Ok(None), || panic!("must not wipe"), || Ok(()));

        assert!(result.is_ok());
    }
}
