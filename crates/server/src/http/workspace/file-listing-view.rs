use std::sync::Arc;

use markhor_contract::folder_files::RootId;
use markhor_contract::ids::EnvironmentId;
use serde::ser::{Serialize, SerializeStruct, Serializer};

use crate::files::list::Listing;

/* same wire shape as FolderFiles */
pub struct FolderFilesView {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub root_id: RootId,
    pub listing: Arc<Listing>,
    pub changed: Vec<String>,
}

impl Serialize for FolderFilesView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("FolderFiles", 8)?;

        out.serialize_field("environment_id", &self.environment_id)?;
        out.serialize_field("root", &self.root)?;
        out.serialize_field("root_id", &self.root_id)?;
        out.serialize_field("source", &self.listing.source)?;
        out.serialize_field("files", &self.listing.files)?;

        if !self.listing.links.is_empty() {
            out.serialize_field("links", &self.listing.links)?;
        }

        if !self.changed.is_empty() {
            out.serialize_field("changed", &self.changed)?;
        }

        out.serialize_field("truncated", &self.listing.truncated)?;
        out.end()
    }
}

#[cfg(test)]
#[path = "file-listing-view-tests.rs"]
mod tests;
