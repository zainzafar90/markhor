use crate::rich::rich_mend_link::{UrlEnd, url_end};
use crate::rich::rich_mend_marks::{
    Scan, drop_marks_from, new_scan, open_marks, run_length, scan_mark_run,
};
use crate::rich::rich_mend_math::{math_spans, opens_math};

/* ported from apps/web markdown-mend-inline.ts */
const PENDING_LINK: &str = "]()";

fn task_box(text: &[char]) -> bool {
    matches!(text, [' ' | 'x' | 'X'])
}

fn scan_backticks(scan: &mut Scan, text: &[char], at: usize) -> usize {
    let run = run_length(text, at);

    match scan.code {
        None => scan.code = Some((run, at + run)),
        Some((ticks, _)) if ticks == run => scan.code = None,
        Some(_) => scan.last_content = (at + run) as isize - 1,
    }

    at + run
}

fn scan_bracket_close(scan: &mut Scan, text: &[char], at: usize) -> usize {
    let open = scan.brackets.pop();

    scan.last_content = at as isize;

    let Some(open) = open else {
        return at + 1;
    };

    drop_marks_from(scan, open + 1);

    let ending = at + 1 == text.len() && !task_box(&text[open + 1..at]);

    if text.get(at + 1) != Some(&'(') && !ending {
        return at + 1;
    }

    let url = if ending {
        UrlEnd::Typing
    } else {
        url_end(scan, text, at + 2)
    };

    match url {
        UrlEnd::Typing => {
            scan.pending_url = Some(at);
            text.len()
        }
        UrlEnd::NotUrl => at + 1,
        UrlEnd::Closed(end) => {
            scan.last_content = end as isize;
            end + 1
        }
    }
}

fn scan_at(scan: &mut Scan, text: &[char], at: usize) -> usize {
    let ch = text[at];

    if scan.code.is_none() && ch == '\\' {
        if at + 1 < text.len() {
            scan.last_content = at as isize + 1;
        }

        return at + 2;
    }

    if ch == '`' {
        return scan_backticks(scan, text, at);
    }

    if scan.code.is_some() {
        scan.last_content = at as isize;
        return at + 1;
    }

    if ch == '$' && opens_math(text, at) {
        scan.last_content = text.len() as isize - 1;

        return text.len();
    }

    if matches!(ch, '*' | '_' | '~') {
        let run = run_length(text, at);

        scan_mark_run(scan, ch, text, at, run);

        return at + run;
    }

    if ch == '[' {
        scan.brackets.push(at);
    } else if ch == ']' {
        return scan_bracket_close(scan, text, at);
    } else if !ch.is_whitespace() {
        scan.last_content = at as isize;
    }

    at + 1
}

fn scan_inline(text: &[char]) -> Scan {
    let mut scan = new_scan(text.len());
    let spans = math_spans(&text.iter().collect::<String>());
    let mut at = 0;

    while at < text.len() {
        if scan.code.is_none()
            && let Some((_, end)) = spans.iter().find(|(start, _)| *start == at)
        {
            scan.last_content = *end as isize - 1;
            at = *end;
            continue;
        }

        at = scan_at(&mut scan, text, at);
    }

    scan
}

fn closers_of(scan: &Scan, text: &[char]) -> String {
    let followed = |at: usize| scan.last_content >= at as isize;
    let mut pending: Vec<(usize, String)> = Vec::new();

    if let Some((ticks, at)) = scan.code
        && followed(at)
    {
        pending.push((at, "`".repeat(ticks)));
    }

    for mark in open_marks(scan) {
        if followed(mark.at) {
            pending.push((mark.at, mark.ch.to_string().repeat(mark.len)));
        }
    }

    if let Some(bracket) = scan.brackets.last().copied()
        && followed(bracket + 1)
        && !task_box(&text[bracket + 1..])
    {
        pending.push((bracket, PENDING_LINK.to_owned()));
    }

    pending.sort_by_key(|entry| std::cmp::Reverse(entry.0));

    pending.into_iter().map(|entry| entry.1).collect()
}

/* null when nothing hangs open */
pub fn close_inline(source: &str) -> Option<String> {
    let text: Vec<char> = source.chars().collect();
    let scan = scan_inline(&text);

    if let Some(pending) = scan.pending_url {
        let kept = &text[..pending];
        let closers = closers_of(&scan, kept);

        return Some(format!(
            "{}{PENDING_LINK}{closers}",
            kept.iter().collect::<String>()
        ));
    }

    let closers = closers_of(&scan, &text);

    if closers.is_empty() {
        return None;
    }

    let end = source.trim_end().chars().count();
    let head: String = text[..end].iter().collect();
    let tail: String = text[end..].iter().collect();

    Some(format!("{head}{closers}{tail}"))
}
