use std::path::PathBuf;

use markhor_contract::project_search::ProjectSearchFile;
use tokio::time::Instant;

use crate::op_error::OpError;
use crate::project_search::index_store::IndexStore;
use crate::project_search::parse::{HIT_OVERHEAD, MAX_REPLY_BYTES, MAX_SHOWN};
use crate::project_search::request::SearchRequest;
use crate::project_search::run::{Searched, TIMEOUT, search};

/* one reply budget for every reference together */
#[derive(Default)]
struct Budget {
    shown: usize,
    bytes: usize,
}

impl Budget {
    /* keeps the hits that fit; None when the file adds nothing */
    fn admit(&mut self, mut file: ProjectSearchFile) -> Option<(ProjectSearchFile, bool)> {
        let mut cost = file.path.len();
        let mut fits = 0;

        for hit in &file.hits {
            cost += hit.text.len() + HIT_OVERHEAD;

            if self.shown + fits >= MAX_SHOWN || self.bytes + cost > MAX_REPLY_BYTES {
                break;
            }

            fits += 1;
        }

        let whole = fits == file.hits.len();

        file.hits.truncate(fits);

        if fits == 0 {
            return None;
        }

        self.shown += fits;
        self.bytes += file.path.len()
            + file
                .hits
                .iter()
                .map(|hit| hit.text.len() + HIT_OVERHEAD)
                .sum::<usize>();

        Some((file, whole))
    }

    fn spent(&self) -> bool {
        self.shown >= MAX_SHOWN || self.bytes >= MAX_REPLY_BYTES
    }
}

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
    let mut budget = Budget::default();
    let deadline = Instant::now() + TIMEOUT;

    for (id, root) in roots {
        if budget.spent() {
            merged.capped = true;

            break;
        }

        let root = match root {
            Ok(root) => root,
            Err(error) => {
                tracing::warn!(%error, reference = %id, "reference folder not searched");
                merged.partial = true;

                continue;
            }
        };
        let Ok(found) = tokio::time::timeout_at(deadline, search(&root, request, store)).await
        else {
            merged.partial = true;

            break;
        };
        let found = found?;

        merged.capped |= found.capped;
        merged.partial |= found.partial;
        merged.indexing |= found.indexing;

        for file in found.files {
            let Some((mut kept, whole)) = budget.admit(file) else {
                merged.capped = true;

                break;
            };

            kept.root_id = Some(id.clone());
            merged.capped |= !whole;
            merged.files.push(kept);
        }
    }

    Ok(merged)
}

#[cfg(test)]
#[path = "project-search-references-tests.rs"]
mod tests;
