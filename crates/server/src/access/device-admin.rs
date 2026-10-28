use std::path::Path;

use crate::access::device_capability::Capability;
use crate::access::device_record::Device;
use crate::access::device_store::{DeviceFile, actor_may_change, change_if};
use crate::access::device_token::device_name;
use crate::push::ownership::revoke_subscriptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    NotFound,
    /* at least one owner device must remain */
    LastOwner,
    /* the asker is gone or no longer an owner */
    NotOwner,
    /* the device is out, but its phone notifications remain */
    CleanupFailed,
}

fn is_last_owner(devices: &[Device], index: usize) -> bool {
    devices[index].owner && devices.iter().filter(|device| device.owner).count() == 1
}

fn position(devices: &[Device], device_id: &str) -> Option<usize> {
    devices
        .iter()
        .position(|device| device.device_id == device_id)
}

/* the asker is checked again inside the locked write; None is the host */
fn guarded(
    data_dir: &Path,
    actor: Option<&str>,
    edit: impl FnOnce(&mut DeviceFile) -> Outcome,
) -> Result<Outcome, String> {
    change_if(data_dir, |file| {
        let outcome = match actor_may_change(file, actor) {
            true => edit(file),
            false => Outcome::NotOwner,
        };

        Ok((outcome, outcome == Outcome::Done))
    })
}

pub fn rename_as(
    data_dir: &Path,
    actor: Option<&str>,
    device_id: &str,
    name: &str,
) -> Result<Outcome, String> {
    let name = device_name(name)?;

    guarded(data_dir, actor, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Outcome::NotFound;
        };

        file.devices[index].name = name;

        Outcome::Done
    })
}

pub fn switch_as(
    data_dir: &Path,
    actor: Option<&str>,
    device_id: &str,
    capability: Capability,
    enabled: bool,
) -> Result<Outcome, String> {
    guarded(data_dir, actor, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Outcome::NotFound;
        };

        file.devices[index].capabilities.set(capability, enabled);

        Outcome::Done
    })
}

/* force skips the last-owner rule, for recovery on the machine */
pub fn revoke_as(
    data_dir: &Path,
    actor: Option<&str>,
    device_id: &str,
    force: bool,
) -> Result<Outcome, String> {
    revoke_with(data_dir, actor, device_id, force, revoke_subscriptions)
}

pub(in crate::access) fn revoke_with(
    data_dir: &Path,
    actor: Option<&str>,
    device_id: &str,
    force: bool,
    cleanup: impl FnOnce(&Path, &str) -> Result<usize, String>,
) -> Result<Outcome, String> {
    let outcome = guarded(data_dir, actor, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Outcome::NotFound;
        };

        if !force && is_last_owner(&file.devices, index) {
            return Outcome::LastOwner;
        }

        file.devices.remove(index);

        Outcome::Done
    })?;

    if !matches!(outcome, Outcome::Done | Outcome::NotFound) {
        return Ok(outcome);
    }

    /* a retry on a gone device still cleans up what a failed run left */
    match cleanup(data_dir, device_id) {
        Ok(removed) if outcome == Outcome::NotFound && removed > 0 => Ok(Outcome::Done),
        Ok(_) => Ok(outcome),
        Err(error) => {
            tracing::error!(%error, device = device_id, "revoked, but push cleanup failed");

            Ok(Outcome::CleanupFailed)
        }
    }
}

pub fn set_owner(data_dir: &Path, device_id: &str, owner: bool) -> Result<Outcome, String> {
    guarded(data_dir, None, |file| {
        let Some(index) = position(&file.devices, device_id) else {
            return Outcome::NotFound;
        };

        if !owner && is_last_owner(&file.devices, index) {
            return Outcome::LastOwner;
        }

        file.devices[index].owner = owner;

        Outcome::Done
    })
}

/* the host token has no device id, so it never needs it */
pub fn self_revoke_unconfirmed(caller: Option<&str>, target: &str, confirmed: bool) -> bool {
    caller == Some(target) && !confirmed
}

#[cfg(test)]
#[path = "device-admin-actor-tests.rs"]
mod actor_tests;
#[cfg(test)]
#[path = "device-admin-tests.rs"]
mod tests;
