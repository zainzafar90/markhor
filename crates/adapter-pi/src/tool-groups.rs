use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::process_table::ProcessRow;

/* pid plus start time names one process */
type Member = (i32, String);

/* pi runs shell tools in their own groups */
#[derive(Debug, Default)]
pub struct ToolGroups {
    /* group id to the members seen in it */
    seen: BTreeMap<i32, BTreeSet<Member>>,
}

impl ToolGroups {
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }

    /* only tables listed while pi's leader is unreaped */
    pub fn note(&mut self, table: &[ProcessRow], leader: i32) {
        self.retain_present(table);

        if !table
            .iter()
            .any(|row| row.pid == leader && row.pgid == leader)
        {
            return;
        }

        let family = descendants(table, leader);

        /* only groups a descendant created */
        for row in table.iter().filter(|row| family.contains(&row.pid)) {
            if row.pgid > 1 && row.pgid != leader && family.contains(&row.pgid) {
                self.seen
                    .entry(row.pgid)
                    .or_default()
                    .insert((row.pid, row.start.clone()));
            }
        }
    }

    /* groups still holding a member we saw */
    pub fn ours(&mut self, table: &[ProcessRow]) -> Vec<i32> {
        self.retain_present(table);

        self.seen.keys().copied().collect()
    }

    fn retain_present(&mut self, table: &[ProcessRow]) {
        let live: HashSet<(i32, i32, &str)> = table
            .iter()
            .map(|row| (row.pgid, row.pid, row.start.as_str()))
            .collect();

        for (group, members) in &mut self.seen {
            members.retain(|(pid, start)| live.contains(&(*group, *pid, start.as_str())));
        }

        self.seen.retain(|_, members| !members.is_empty());
    }
}

fn descendants(table: &[ProcessRow], leader: i32) -> HashSet<i32> {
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

    family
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

    fn pi() -> ProcessRow {
        row(10, 1, 10, "pi")
    }

    const NONE: [i32; 0] = [];

    #[test]
    fn descendants_in_groups_they_created_are_recorded() {
        let table = [
            pi(),
            row(11, 10, 10, "pi child"),
            row(20, 10, 20, "shell"),
            row(21, 20, 20, "tool"),
            row(30, 21, 30, "nested"),
            row(40, 1, 40, "stranger"),
            row(41, 10, 40, "joined a stranger"),
        ];
        let mut groups = ToolGroups::default();

        groups.note(&table, 10);

        assert_eq!(groups.ours(&table), [20, 30]);
    }

    #[test]
    fn an_absent_leader_is_no_proof_of_ownership() {
        let mut groups = ToolGroups::default();

        groups.note(&[pi(), row(20, 10, 20, "shell")], 10);

        assert_eq!(groups.ours(&[row(21, 1, 20, "unseen member")]), NONE);
        assert!(groups.is_empty(), "record dropped with the group");
    }

    #[test]
    fn a_seen_member_keeps_its_group_ours_after_the_leader_exits() {
        let mut groups = ToolGroups::default();

        groups.note(
            &[pi(), row(20, 10, 20, "shell"), row(21, 20, 20, "tool")],
            10,
        );

        assert_eq!(groups.ours(&[row(21, 1, 20, "tool")]), [20]);
        assert_eq!(groups.ours(&[row(21, 1, 20, "reused pid")]), NONE);
        assert_eq!(groups.ours(&[row(21, 1, 20, "tool")]), NONE);
    }

    #[test]
    fn a_new_owned_generation_replaces_a_gone_one() {
        let mut groups = ToolGroups::default();

        groups.note(&[pi(), row(20, 10, 20, "old")], 10);
        groups.note(&[pi(), row(20, 10, 20, "new")], 10);

        assert_eq!(groups.ours(&[row(20, 10, 20, "new")]), [20]);
    }

    #[test]
    fn a_table_without_pi_records_nothing() {
        let mut groups = ToolGroups::default();
        let table = [row(10, 1, 99, "reused pi pid"), row(20, 10, 20, "child")];

        groups.note(&table, 10);

        assert!(groups.is_empty());
    }
}
