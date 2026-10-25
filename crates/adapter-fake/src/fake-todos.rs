use crate::fake_script::Script;

/* 50 TodoWrite snapshots of 100 items, for the S16 gate */
pub const TODOS_DIRECTIVE: &str = "[fake:todos]";

const SNAPSHOTS: usize = 50;
const ITEMS: usize = 100;
const EVERY_MS: u64 = 60;

/* the generated text needs no JSON escaping */
fn snapshot(done: usize) -> String {
    let items: Vec<String> = (0..ITEMS)
        .map(|index| {
            let status = match index {
                index if index < done => "completed",
                index if index == done => "in_progress",
                _ => "pending",
            };

            format!(
                r#"{{"content":"Step {} of the long plan: check module {} and its tests","status":"{status}","activeForm":"Working"}}"#,
                index + 1,
                index % 17
            )
        })
        .collect();

    format!(r#"{{"todos":[{}]}}"#, items.join(","))
}

/* the last snapshot leaves one item in progress */
pub fn todos_script(started: Script) -> Script {
    (0..SNAPSHOTS)
        .fold(started, |script, step| {
            let done = (step * 2).min(ITEMS - 1);
            let id = format!("todo-{step}");

            script
                .tool_call(&id, "TodoWrite", &snapshot(done))
                .tool_result(&id, false, "ok")
                .delay_ms(EVERY_MS)
        })
        .text("Plan written.")
        .completed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_has_every_item_and_one_in_progress() {
        let text = snapshot(4);

        assert_eq!(text.matches("\"content\"").count(), ITEMS);
        assert_eq!(text.matches("in_progress").count(), 1);
        assert!(text.len() > 4 * 1024, "past the 4 KiB preview");
    }
}
