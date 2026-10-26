use std::sync::Arc;

use serde::ser::{Serialize, SerializeStruct, Serializer};
use zenro_contract::folder_files::RootId;
use zenro_contract::ids::EnvironmentId;

use crate::files::list::Listing;

/* wire shape of FolderFiles, paths read from the cached listing */
pub struct FolderFilesView {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub root_id: RootId,
    pub listing: Arc<Listing>,
}

impl Serialize for FolderFilesView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("FolderFiles", 6)?;

        out.serialize_field("environment_id", &self.environment_id)?;
        out.serialize_field("root", &self.root)?;
        out.serialize_field("root_id", &self.root_id)?;
        out.serialize_field("source", &self.listing.source)?;
        out.serialize_field("files", &self.listing.files)?;
        out.serialize_field("truncated", &self.listing.truncated)?;
        out.end()
    }
}

#[cfg(test)]
#[path = "file-listing-view-tests.rs"]
mod tests;
