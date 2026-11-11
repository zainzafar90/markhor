use std::path::Path;

use crate::configured_model::{
    SettingsRoots, managed_groups, native_roots, read_all, unmanaged_files,
};
use crate::managed_source::select;

/* managed list replaces others; else scopes join; empty means no limit */
pub fn native_available_models(cwd: &Path, config_root: Option<&Path>) -> Vec<String> {
    available_from(&native_roots(cwd, config_root))
}

fn available_from(roots: &SettingsRoots) -> Vec<String> {
    let selection = select(managed_groups(roots).iter().map(|group| read_all(group)));

    if let Some(managed) = selection.available_models() {
        return managed;
    }

    read_all(&unmanaged_files(roots))
        .into_iter()
        .filter_map(|doc| doc.available)
        .flatten()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
#[path = "available-models-tests.rs"]
mod tests;
