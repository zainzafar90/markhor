use std::fs;
use std::path::{Path, PathBuf};

use markhor_contract::project::ReferenceDir;
use serde_json::Value;

use crate::reference::edit_denials;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 20_000;
const SKIPPED: [&str; 3] = [".git", "node_modules", "target"];

pub fn link_denials(cwds: &[PathBuf], references: &[ReferenceDir]) -> Vec<Value> {
    let mut rules = Vec::new();

    for real in references
        .iter()
        .filter_map(|r| Path::new(&r.path).canonicalize().ok())
    {
        for cwd in cwds {
            for link in links_into(cwd, &real) {
                let relative = link.strip_prefix(cwd).ok().and_then(Path::to_str);

                rules.extend(
                    link.to_str()
                        .into_iter()
                        .chain(relative)
                        .flat_map(edit_denials),
                );
            }
        }
    }

    rules
}

/* symlinks under cwd that resolve into the reference; bounded walk */
pub fn links_into(cwd: &Path, reference: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut seen = 0;

    walk(cwd, reference, 0, &mut seen, &mut found);

    found
}

fn walk(dir: &Path, reference: &Path, depth: usize, seen: &mut usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        *seen += 1;

        if *seen > MAX_ENTRIES {
            return;
        }

        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };

        if kind.is_symlink() {
            if path
                .canonicalize()
                .is_ok_and(|real| real.starts_with(reference))
            {
                found.push(path);
            }
        } else if kind.is_dir() && depth < MAX_DEPTH && !is_skipped(&path) {
            walk(&path, reference, depth + 1, seen, found);
        }
    }
}

fn is_skipped(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| SKIPPED.contains(&name))
}
