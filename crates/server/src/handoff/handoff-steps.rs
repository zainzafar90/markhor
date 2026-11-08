const EDITED: &str = "Edited ";

fn is_clean_edit(line: &str) -> bool {
    line.starts_with(EDITED) && !line.contains(" · ")
}

fn flush(run: &mut Vec<String>, out: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();

    run.retain(|line| seen.insert(line.clone()));

    match run.len() {
        0 => {}
        1 => out.append(run),
        count => {
            out.push(format!("{EDITED}{count} files"));
            run.clear();
        }
    }
}

/* a failed edit stays on its own line */
pub fn merge_edits(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut run = Vec::new();

    for line in lines {
        if is_clean_edit(line) {
            run.push(line.clone());

            continue;
        }

        flush(&mut run, &mut out);
        out.push(line.clone());
    }

    flush(&mut run, &mut out);

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn a_run_of_edits_becomes_one_count_line() {
        let merged = merge_edits(&lines(&["Edited a.rs", "Edited b.rs", "Edited c.rs"]));

        assert_eq!(merged, lines(&["Edited 3 files"]));
    }

    #[test]
    fn a_lone_edit_and_other_steps_keep_their_lines() {
        let input = lines(&["Edited a.rs", "Ran `ls`", "Edited b.rs", "Edited b.rs"]);

        assert_eq!(
            merge_edits(&input),
            lines(&["Edited a.rs", "Ran `ls`", "Edited b.rs"])
        );
    }

    #[test]
    fn a_file_edited_twice_counts_once() {
        let input = lines(&["Edited a.rs", "Edited b.rs", "Edited a.rs"]);

        assert_eq!(merge_edits(&input), lines(&["Edited 2 files"]));
    }

    #[test]
    fn a_failed_edit_is_never_folded_into_a_count() {
        let input = lines(&["Edited a.rs", "Edited b.rs · failed", "Edited c.rs"]);

        assert_eq!(merge_edits(&input), input);
    }
}
