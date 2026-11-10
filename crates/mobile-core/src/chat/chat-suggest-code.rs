/* the open fence after this line, or none */
fn fence_after(open: Option<&str>, line: &str) -> Option<String> {
    let bare = line.trim();

    let Some(open) = open else {
        let lead = line.len() - line.trim_start_matches(' ').len();
        let run: String = line
            .trim_start_matches(' ')
            .chars()
            .take_while(|c| *c == '`' || *c == '~')
            .collect();
        let same = run.chars().all(|c| run.starts_with(c));

        return (lead <= 3 && run.len() >= 3 && same).then_some(run);
    };

    let fill = open.chars().next().unwrap_or('`');
    let closes = bare.len() >= open.len() && bare.chars().all(|c| c == fill);

    (!closes).then(|| open.to_owned())
}

/* a span closes on an equal-length backtick run */
fn inline_open(line: &str) -> bool {
    let mut open = 0;
    let mut run = 0;

    for c in line.chars().chain(std::iter::once(' ')) {
        if c == '`' {
            run += 1;
            continue;
        }

        if run > 0 {
            if open == 0 {
                open = run;
            } else if run == open {
                open = 0;
            }
        }

        run = 0;
    }

    open != 0
}

pub fn in_code(before_caret: &str) -> bool {
    let mut lines: Vec<&str> = before_caret.split('\n').collect();
    let current = lines.pop().unwrap_or("");
    let mut fence: Option<String> = None;

    for line in lines {
        fence = fence_after(fence.as_deref(), line);
    }

    let now = fence_after(fence.as_deref(), current);

    now.is_some() || (fence.is_none() && inline_open(current))
}
