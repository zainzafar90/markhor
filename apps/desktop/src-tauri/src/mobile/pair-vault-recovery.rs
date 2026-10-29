use std::sync::{Mutex, PoisonError};

use crate::mobile::state::Pairing;

pub const CORRUPT_MARKER: &str = "vault-corrupt";

pub fn is_corrupt(error: &str) -> bool {
    error.contains(CORRUPT_MARKER)
}

const TRY_AGAIN: &str = "Secure storage is busy. Try again.";

/* one writer at a time: saves wait for a wipe */
pub fn guarded<T>(gate: &Mutex<()>, operation: impl FnOnce() -> T) -> T {
    let _held = gate.lock().unwrap_or_else(PoisonError::into_inner);

    operation()
}

/* verify storage before any claim */
pub fn prepare_storage(
    gate: &Mutex<()>,
    read: impl FnOnce() -> Result<Option<Pairing>, String>,
    reset: impl FnOnce() -> Result<(), String>,
    probe: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    guarded(gate, || match read() {
        Ok(_) => probe(),
        Err(error) if is_corrupt(&error) => {
            log::warn!("saved pairing is unreadable; wiping it");
            reset()?;
            probe()
        }
        Err(_) => {
            log::warn!("secure storage read failed; not wiping");
            Err(TRY_AGAIN.to_owned())
        }
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn corrupt() -> String {
        format!("keystore read failed: {CORRUPT_MARKER}: bad tag")
    }

    #[test]
    fn a_corrupt_record_is_wiped_under_the_gate_then_probed() {
        let gate = Mutex::new(());
        let wiped = Cell::new(false);
        let probed = Cell::new(false);

        let result = prepare_storage(
            &gate,
            || Err(corrupt()),
            || {
                assert!(gate.try_lock().is_err(), "a save must wait for the wipe");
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
        assert!(gate.try_lock().is_ok());
    }

    #[test]
    fn a_transient_read_failure_never_wipes_and_says_try_again() {
        let gate = Mutex::new(());
        let result = prepare_storage(
            &gate,
            || Err("keystore read failed: UnrecoverableKeyException".to_owned()),
            || panic!("must not wipe"),
            || panic!("must not probe"),
        );

        assert_eq!(result, Err(TRY_AGAIN.to_owned()));
    }

    #[test]
    fn a_failed_wipe_or_probe_blocks_the_claim() {
        let gate = Mutex::new(());
        let wipe = prepare_storage(
            &gate,
            || Err(corrupt()),
            || Err("wipe".to_owned()),
            || Ok(()),
        );
        let probe = prepare_storage(
            &gate,
            || Ok(None),
            || Ok(()),
            || Err("key unusable".to_owned()),
        );

        assert_eq!(wipe, Err("wipe".to_owned()));
        assert_eq!(probe, Err("key unusable".to_owned()));
    }

    #[test]
    fn a_healthy_store_is_only_probed() {
        let gate = Mutex::new(());
        let result = prepare_storage(&gate, || Ok(None), || panic!("must not wipe"), || Ok(()));

        assert!(result.is_ok());
    }

    #[test]
    fn guarded_saves_hold_the_gate() {
        let gate = Mutex::new(());

        guarded(&gate, || assert!(gate.try_lock().is_err()));
        assert!(gate.try_lock().is_ok());
    }
}
