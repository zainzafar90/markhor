use std::path::PathBuf;

use crate::op_error::OpError;
use crate::project_search::index_store::IndexStore;
use crate::project_search::request::SearchRequest;
use crate::project_search::run::{Searched, search};

pub async fn search_references(
    roots: Vec<(String, Result<PathBuf, OpError>)>,
    request: &SearchRequest,
    store: &IndexStore,
) -> Result<Searched, OpError> {
    let mut merged = Searched {
        files: Vec::new(),
        capped: false,
        partial: false,
        indexing: false,
    };

    for (id, root) in roots {
        let root = match root {
            Ok(root) => root,
            Err(error) => {
                tracing::warn!(%error, reference = %id, "reference folder not searched");
                merged.partial = true;

                continue;
            }
        };
        let mut found = search(&root, request, store).await?;

        for file in &mut found.files {
            file.root_id = Some(id.clone());
        }

        merged.files.append(&mut found.files);
        merged.capped |= found.capped;
        merged.partial |= found.partial;
        merged.indexing |= found.indexing;
    }

    Ok(merged)
}
