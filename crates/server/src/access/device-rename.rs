use std::path::Path;

use crate::access::device_admin::{Outcome, rename_as};

/* false when no device has that id */
pub fn rename_device(data_dir: &Path, device_id: &str, name: &str) -> Result<bool, String> {
    rename_as(data_dir, None, device_id, name).map(|outcome| outcome == Outcome::Done)
}

#[cfg(test)]
#[path = "device-rename-tests.rs"]
mod tests;
