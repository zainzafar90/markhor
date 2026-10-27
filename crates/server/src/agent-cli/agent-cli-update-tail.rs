use std::collections::VecDeque;

use zenro_contract::agent_cli::MAX_UPDATE_OUTPUT_BYTES;
use zenro_contract::stderr_redact::redact_line;

use crate::agent_cli::run::Stream;

const TOO_LONG: &str = "[line too long]";

/* one unfinished line of one stream */
#[derive(Default)]
struct Partial {
    open: Vec<u8>,
    /* an oversized line is dropped to its end */
    skipping: bool,
}

impl Partial {
    fn extend(&mut self, body: &[u8]) {
        if self.skipping {
            return;
        }

        self.open.extend_from_slice(body);

        /* a redrawn line shows only its last draw; a final CR may end CRLF */
        let end = self.open.len().saturating_sub(1);

        if let Some(redraw) = self.open[..end].iter().rposition(|byte| *byte == b'\r') {
            self.open.drain(..=redraw);
        }

        if self.open.len() > MAX_UPDATE_OUTPUT_BYTES {
            self.open.clear();
            self.skipping = true;
        }
    }

    fn shown(&self) -> Option<String> {
        match (self.skipping, self.open.is_empty()) {
            (true, _) => Some(TOO_LONG.to_owned()),
            (false, false) => Some(clean_line(&self.open)),
            (false, true) => None,
        }
    }

    fn finish(&mut self) -> String {
        let line = self.shown().unwrap_or_default();

        self.skipping = false;
        self.open.clear();

        line
    }
}

/* lines are redacted whole, before any cut; each stream has its own partial line */
#[derive(Default)]
pub struct Tail {
    lines: VecDeque<String>,
    kept: usize,
    out: Partial,
    err: Partial,
}

impl Tail {
    pub fn push(&mut self, stream: Stream, chunk: &[u8]) {
        for piece in chunk.split_inclusive(|byte| *byte == b'\n') {
            let (body, ended) = match piece.strip_suffix(b"\n") {
                Some(body) => (body, true),
                None => (piece, false),
            };
            let partial = match stream {
                Stream::Out => &mut self.out,
                Stream::Err => &mut self.err,
            };

            partial.extend(body);

            if ended {
                let line = partial.finish();

                self.keep(line);
            }
        }
    }

    fn keep(&mut self, line: String) {
        self.kept += line.len() + 1;
        self.lines.push_back(line);

        while self.kept > MAX_UPDATE_OUTPUT_BYTES
            && let Some(old) = self.lines.pop_front()
        {
            self.kept -= old.len() + 1;
        }
    }

    pub fn text(&self) -> String {
        let mut shown: Vec<String> = self.lines.iter().cloned().collect();

        shown.extend(self.out.shown());
        shown.extend(self.err.shown());

        let text = shown.join("\n");
        let mut from = text.len().saturating_sub(MAX_UPDATE_OUTPUT_BYTES);

        while !text.is_char_boundary(from) {
            from += 1;
        }

        text[from..].to_owned()
    }

    pub fn last_line(&self) -> Option<String> {
        self.text()
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map(|line| line.trim().chars().take(200).collect())
    }
}

/* escapes would redraw the page log */
fn clean_line(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    let text = strip_escapes(&text);
    let text = text.strip_suffix('\r').unwrap_or(&text);
    let text = text.rsplit('\r').next().unwrap_or(text);
    let plain: String = text
        .chars()
        .map(|c| if c.is_control() && c != '\t' { ' ' } else { c })
        .collect();

    redact_line(&plain)
}

/* whole CSI, OSC and two-byte sequences */
fn strip_escapes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => skip_escape(&mut chars),
            '\u{9b}' => skip_csi(&mut chars),
            _ => out.push(c),
        }
    }

    out
}

fn skip_escape(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    match chars.next() {
        Some('[') => skip_csi(chars),
        Some(']') => skip_string(chars),
        /* ESC ( B and the like take one more byte */
        Some('(' | ')' | '*' | '+' | '#' | '%') => {
            chars.next();
        }
        _ => {}
    }
}

fn skip_csi(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    for c in chars.by_ref() {
        if ('\u{40}'..='\u{7e}').contains(&c) {
            return;
        }
    }
}

/* ends at BEL or ESC backslash */
fn skip_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while let Some(c) = chars.next() {
        match c {
            '\u{7}' => return,
            '\u{1b}' if chars.peek() == Some(&'\\') => {
                chars.next();

                return;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "agent-cli-update-tail-tests.rs"]
mod tests;
