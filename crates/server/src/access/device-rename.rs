use std::path::Path;

use crate::access::device_store::change;
use crate::access::device_token::device_name;

/* false when no device has that id */
pub fn rename_device(data_dir: &Path, device_id: &str, name: &str) -> Result<bool, String> {
    let name = device_name(name)?;

    change(data_dir, |file| {
        let Some(device) = file
            .devices
            .iter_mut()
            .find(|device| device.device_id == device_id)
        else {
            return Ok(false);
        };

        device.name = name;

        Ok(true)
    })
}

#[cfg(test)]
#[path = "device-rename-tests.rs"]
mod tests;
