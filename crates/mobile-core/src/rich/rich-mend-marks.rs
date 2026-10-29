/* ported from apps/web markdown-mend-marks.ts */
#[derive(Debug, Clone, Copy)]
pub struct OpenMark {
    pub ch: char,
    pub len: usize,
    pub at: usize,
}

pub struct Scan {
    pub marks: [Vec<OpenMark>; 3],
    pub brackets: Vec<usize>,
    pub code: Option<(usize, usize)>,
    pub last_content: isize,
    pub pending_url: Option<usize>,
    pub url_budget: i64,
}

pub fn slot(ch: char) -> usize {
    match ch {
        '*' => 0,
        '_' => 1,
        _ => 2,
    }
}

pub fn new_scan(len: usize) -> Scan {
    Scan {
        marks: [Vec::new(), Vec::new(), Vec::new()],
        brackets: Vec::new(),
        code: None,
        last_content: -1,
        pending_url: None,
        url_budget: 2 * len as i64 + 4_096,
    }
}

pub fn open_marks(scan: &Scan) -> Vec<OpenMark> {
    scan.marks.iter().flatten().copied().collect()
}

/* marks opened at or after from stay literal */
pub fn drop_marks_from(scan: &mut Scan, from: usize) {
    for stack in &mut scan.marks {
        while stack.last().is_some_and(|mark| mark.at >= from) {
            stack.pop();
        }
    }
}

pub fn run_length(text: &[char], at: usize) -> usize {
    text[at..].iter().take_while(|ch| **ch == text[at]).count()
}

fn close_innermost(scan: &mut Scan, ch: char, run: usize) -> usize {
    let Some(mark) = scan.marks[slot(ch)].pop() else {
        return run;
    };
    let taken = run.min(mark.len);
    let left = mark.len - taken;

    drop_marks_from(scan, mark.at + 1);

    if left > 0 {
        scan.marks[slot(ch)].push(OpenMark { len: left, ..mark });
    }

    run - taken
}

/* the web tests one UTF-16 unit, so a supplementary letter is never a word char */
fn word(ch: Option<char>) -> bool {
    ch.is_some_and(|ch| u32::from(ch) <= 0xFFFF && ch.is_alphanumeric())
}

pub fn scan_mark_run(scan: &mut Scan, ch: char, text: &[char], at: usize, run: usize) {
    let end = at + run;
    let before = at.checked_sub(1).and_then(|i| text.get(i)).copied();
    let after = text.get(end).copied();

    /* GFM strikethrough is exactly ~~ */
    if ch == '~' && run > 2 {
        scan.last_content = end as isize - 1;
        return;
    }

    /* intraword _ and single * stay literal: 2*3 */
    if word(before) && word(after) && (ch == '_' || (ch == '*' && run == 1)) {
        scan.last_content = end as isize - 1;
        return;
    }

    let can_close = before.is_some_and(|c| !c.is_whitespace());
    let can_open = after.is_some_and(|c| !c.is_whitespace());
    let rest = if can_close {
        close_innermost(scan, ch, run)
    } else {
        run
    };

    if rest == 0 {
        return;
    }

    /* a lone ~ only finishes a half-streamed closer */
    if can_open && (ch != '~' || rest == 2) {
        scan.marks[slot(ch)].push(OpenMark {
            ch,
            len: rest,
            at: end,
        });
    } else {
        scan.last_content = end as isize - 1;
    }
}
