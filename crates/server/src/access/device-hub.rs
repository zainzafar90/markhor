use std::path::Path;

use crate::access::device_capability::Capability;
use crate::access::device_store::{Minted, add_device, change, now_unix};
use crate::access::device_token::device_name;

/* a token minted for the hub that drives moves */
pub fn mint_hub_device(data_dir: &Path, name: &str) -> Result<Minted, String> {
    let name = device_name(name)?;
    let now = now_unix()?;

    change(data_dir, |file| {
        let minted = add_device(file, name, now, false, None)?;

        file.devices
            .iter_mut()
            .filter(|device| device.device_id == minted.device_id)
            .for_each(|device| device.capabilities.set(Capability::Hub, true));

        Ok(minted)
    })
}
