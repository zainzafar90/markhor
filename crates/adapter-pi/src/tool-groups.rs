use std::collections::{BTreeMap, HashSet};

use crate::process_table::ProcessRow;

/* pi runs shell tools in their own groups */
#[derive(Debug, Default)]
pub struct ToolGroups {
    /* group id to its leader's start time */
    seen: BTreeMap<i32, Option<String>>,
}

impl ToolGroups {
    /* only while pi's leader is unreaped */
    pub fn note(&mut self, table: &[ProcessRow], leader: i32) {
        let mut family = HashSet::from([leader]);
        let mut grew = true;

        while grew {
            grew = false;

            for row in table {
                if family.contains(&row.ppid) && family.insert(row.pid) {
                    grew = true;
                }
            }
        }

        for row in table.iter().filter(|row| family.contains(&row.pid)) {
            if row.pgid > 1 && row.pgid != leader {
                self.seen
                    .entry(row.pgid)
                    .or_insert_with(|| start_of(table, row.pgid));
            }
        }
    }

    /* a live leader with another start time is a reused id */
    pub fn ours(&self, table: &[ProcessRow]) -> Vec<i32> {
        self.seen
            .iter()
            .filter(
                |(group, start)| match table.iter().find(|row| row.pid == **group) {
                    Some(row) => start.as_deref() == Some(row.start.as_str()),
                    None => true,
                },
            )
            .map(|(group, _)| *group)
            .collect()
    }
}

fn start_of(table: &[ProcessRow], pid: i32) -> Option<String> {
    table
        .iter()
        .find(|row| row.pid == pid)
        .map(|row| row.start.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pid: i32, ppid: i32, pgid: i32, start: &str) -> ProcessRow {
        ProcessRow {
            pid,
            ppid,
            pgid,
            start: start.to_owned(),
        }
    }

    #[test]
    fn descendants_in_other_groups_are_recorded() {
        let table = [
            row(10, 1, 10, "pi"),
            row(11, 10, 10, "pi child"),
            row(20, 10, 20, "shell"),
            row(21, 20, 20, "tool"),
            row(30, 21, 30, "nested"),
            row(40, 1, 40, "stranger"),
        ];
        let mut groups = ToolGroups::default();

        groups.note(&table, 10);

        assert_eq!(groups.ours(&table), [20, 30]);
    }

    #[test]
    fn a_group_survives_its_leader_but_not_pid_reuse() {
        let mut groups = ToolGroups::default();

        groups.note(&[row(10, 1, 10, "pi"), row(20, 10, 20, "shell")], 10);
        groups.note(&[row(10, 1, 10, "pi"), row(31, 10, 30, "orphan")], 10);

        assert_eq!(groups.ours(&[row(21, 1, 20, "left")]), [20, 30]);
        assert_eq!(
            groups.ours(&[row(20, 1, 20, "new"), row(30, 1, 30, "new")]),
            [] as [i32; 0]
        );
        assert_eq!(groups.ours(&[row(20, 1, 20, "shell")]), [20, 30]);
    }
}
