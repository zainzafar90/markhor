use std::path::Path;

use crate::access::device_record::Device;
use crate::access::device_store::change;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    NotFound,
    /* at least one owner device must remain */
    LastOwner,
}

fn is_last_owner(devices: &[Device], index: usize) -> bool {
    devices[index].owner && devices.iter().filter(|device| device.owner).count() == 1
}

fn position(devices: &[Device], device_id: &str) -> Option<usize> {
    devices
        .iter()
        .position(|device| device.device_id == device_id)
}

/* the check and the removal share one locked write */
pub fn revoke_guarded(data_dir: &Path, device_id: &str) -> Result<Outcome, String> {
    let outcome = change(data_dir, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Ok(Outcome::NotFound);
        };

        if is_last_owner(&file.devices, index) {
            return Ok(Outcome::LastOwner);
        }

        file.devices.remove(index);

        Ok(Outcome::Done)
    })?;

    if outcome == Outcome::Done {
        crate::push::ownership::revoke_subscriptions(data_dir, device_id)?;
    }

    Ok(outcome)
}

pub fn set_owner(data_dir: &Path, device_id: &str, owner: bool) -> Result<Outcome, String> {
    change(data_dir, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Ok(Outcome::NotFound);
        };

        if !owner && is_last_owner(&file.devices, index) {
            return Ok(Outcome::LastOwner);
        }

        file.devices[index].owner = owner;

        Ok(Outcome::Done)
    })
}

/* the host token has no device id, so it never needs it */
pub fn self_revoke_unconfirmed(caller: Option<&str>, target: &str, confirmed: bool) -> bool {
    caller == Some(target) && !confirmed
}

#[cfg(test)]
#[path = "device-admin-tests.rs"]
mod tests;
