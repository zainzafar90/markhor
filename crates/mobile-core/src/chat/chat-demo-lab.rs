use crate::chat::chat_demo::{PAGE_TURNS, Rows, Seed, assistant, group, reasoning, user};
use crate::ffi::ffi_records_chat::RowBody;

const LAB_TURNS: usize = 600;

fn lab_turn(n: usize, rows: &mut Rows) {
    rows.push(user(n, &format!("Turn {n}: tweak the settings screen")));

    if n.is_multiple_of(5) {
        rows.push(reasoning(n));
    }

    if n.is_multiple_of(3) {
        rows.push(group(n));
    }

    rows.push(assistant(n, n.is_multiple_of(10)));

    if n == 150 {
        rows.push((
            "cmp".to_owned(),
            RowBody::Compaction {
                label: "Context compacted \u{b7} 180K \u{2192} 24K".to_owned(),
            },
        ));
    }

    if n == 300 {
        rows.push((
            "swt".to_owned(),
            RowBody::AgentSwitch {
                label: "Switched from Claude to Codex".to_owned(),
            },
        ));
    }
}

pub fn lab() -> Seed {
    let mut pages: Vec<Rows> = Vec::new();

    for start in (0..LAB_TURNS).step_by(PAGE_TURNS) {
        let mut rows = Vec::new();

        (start + 1..=start + PAGE_TURNS).for_each(|n| lab_turn(n, &mut rows));
        pages.push(rows);
    }

    let newest = pages.pop().unwrap_or_default();

    Seed {
        rows: newest,
        older: pages,
        context: 88,
    }
}
