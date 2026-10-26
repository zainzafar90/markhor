use std::collections::HashMap;

use crate::preview::scan_parse::origin_in;
use crate::preview::scan_table::Table;

const MAX_DEPTH: usize = 64;

/* the marker is fixed when a process starts, so it is read once */
#[derive(Default)]
pub struct Origins {
    seen: HashMap<(u32, String), Option<String>>,
}

impl Origins {
    /* own marker, else the nearest ancestor's; never past Zenro itself */
    pub fn resolve(
        &mut self,
        pid: u32,
        table: &Table,
        own_pid: u32,
        read: &mut impl FnMut(u32) -> Option<Vec<u8>>,
    ) -> Option<String> {
        let mut at = pid;

        for _ in 0..MAX_DEPTH {
            if at <= 1 || at == own_pid {
                return None;
            }

            let process = table.processes.get(&at)?;
            let key = (at, process.start.clone());
            let marker = match self.seen.get(&key) {
                Some(known) => known.clone(),
                None => match read(at) {
                    Some(environment) => {
                        let found = origin_in(&environment);

                        /* an ancestor seen only by its parent link is read each scan */
                        if !process.start.is_empty() {
                            self.seen.insert(key, found.clone());
                        }

                        found
                    }
                    /* unreadable now: asked again next scan */
                    None => None,
                },
            };

            if marker.is_some() {
                return marker;
            }

            if process.parent == at {
                return None;
            }

            at = process.parent;
        }

        None
    }

    /* forget processes that no longer run */
    pub fn retain_running(&mut self, table: &Table) {
        self.seen.retain(|(pid, start), _| {
            table
                .processes
                .get(pid)
                .is_some_and(|process| &process.start == start)
        });
    }
}

#[cfg(test)]
#[path = "preview-scan-origin-tests.rs"]
mod tests;
