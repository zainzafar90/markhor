use std::collections::HashMap;

use crate::preview::scan_parse::origin_in;
use crate::preview::scan_table::Table;

const MAX_DEPTH: usize = 64;

#[derive(Default)]
pub struct Origins {
    seen: HashMap<(u32, String), Option<String>>,
}

impl Origins {
    /* never walk past markhor itself */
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

                        /* unknown start: read again each scan */
                        if !process.start.is_empty() {
                            self.seen.insert(key, found.clone());
                        }

                        found
                    }
                    /* unreadable: asked again, never cached */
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
