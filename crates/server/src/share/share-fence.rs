/* a fence line: up to 3 spaces, then 3 or more of one mark */
fn fence_of(line: &str) -> Option<(char, usize, &str)> {
    let indent = line.len() - line.trim_start_matches(' ').len();

    if indent > 3 {
        return None;
    }

    let rest = &line[indent..];
    let mark = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let run = rest.chars().take_while(|c| *c == mark).count();

    (run >= 3).then(|| (mark, run, &rest[run..]))
}

/* closes a fence the text left open, so later blocks stay blocks */
pub fn close_fences(text: &str) -> String {
    let mut open: Option<(char, usize)> = None;

    for line in text.lines() {
        let Some((mark, run, tail)) = fence_of(line) else {
            continue;
        };

        open = match open {
            None => Some((mark, run)),
            Some((open_mark, open_run))
                if mark == open_mark && run >= open_run && tail.trim().is_empty() =>
            {
                None
            }
            still => still,
        };
    }

    match open {
        None => text.to_owned(),
        Some((mark, run)) => format!("{text}\n{}", mark.to_string().repeat(run)),
    }
}

/* longer than any run of backticks inside */
pub fn fence_for(content: &str) -> String {
    let mut longest = 0;
    let mut run = 0;

    for c in content.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }

    "`".repeat(longest.max(2) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_fence_is_closed_with_the_same_mark_and_length() {
        assert_eq!(close_fences("a\n````rust\nx"), "a\n````rust\nx\n````");
        assert_eq!(close_fences("~~~\nx"), "~~~\nx\n~~~");
    }

    #[test]
    fn a_closed_fence_and_plain_text_are_unchanged() {
        assert_eq!(close_fences("```\nx\n```\ntext"), "```\nx\n```\ntext");
        assert_eq!(close_fences("no fences"), "no fences");
    }

    #[test]
    fn a_shorter_or_different_mark_does_not_close_a_fence() {
        assert_eq!(close_fences("````\nx\n```"), "````\nx\n```\n````");
        assert_eq!(close_fences("```\nx\n~~~"), "```\nx\n~~~\n```");
    }

    #[test]
    fn a_fence_line_with_text_after_the_marks_does_not_close() {
        assert_eq!(close_fences("```\nx\n``` y"), "```\nx\n``` y\n```");
    }

    #[test]
    fn the_output_fence_outgrows_the_backticks_inside() {
        assert_eq!(fence_for("plain"), "```");
        assert_eq!(fence_for("a ``` b"), "````");
        assert_eq!(fence_for("`````"), "``````");
    }
}
