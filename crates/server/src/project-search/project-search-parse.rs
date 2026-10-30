use markhor_contract::project_search::{ProjectSearchFile, ProjectSearchHit};

use crate::git::capped::Flow;

pub const MAX_SHOWN: usize = 500;
pub const PER_FILE: usize = 20;
pub const MAX_COUNT: usize = 200;
pub const LINE_CHARS: usize = 300;
pub const MAX_REPLY_BYTES: usize = 240_000;

/* json keys and punctuation around one hit */
const HIT_OVERHEAD: usize = 24;

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub path: String,
    pub line: u32,
    pub column: usize,
    pub text: Vec<u8>,
}

/* the cut-around column leads the window by this many characters */
const LEAD_CHARS: usize = 60;

/* path, line, column, text split by NUL, as `git grep -z` prints */
pub fn parse_record(raw: &[u8]) -> Option<Record> {
    let (path, rest) = split_at_byte(raw, 0)?;
    let (line, rest) = split_at_byte(rest, 0)?;
    let (column, text) = split_at_byte(rest, 0)?;
    let path = std::str::from_utf8(path)
        .ok()
        .filter(|path| !path.is_empty())?;

    Some(Record {
        path: path.to_owned(),
        line: number(line)?,
        column: number(column)?,
        text: text.to_vec(),
    })
}

fn split_at_byte(raw: &[u8], byte: u8) -> Option<(&[u8], &[u8])> {
    let at = raw.iter().position(|candidate| *candidate == byte)?;

    Some((&raw[..at], &raw[at + 1..]))
}

fn number<T: std::str::FromStr>(digits: &[u8]) -> Option<T> {
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/* one line cut to LINE_CHARS around the match, CR and indent trimmed */
pub fn display_text(raw: &[u8], column: usize) -> String {
    let text = String::from_utf8_lossy(raw);
    let text = text.trim_end_matches('\r');
    let total = text.chars().count();

    if total <= LINE_CHARS {
        return text.trim_start().to_owned();
    }

    let before = &raw[..column.saturating_sub(1).min(raw.len())];
    let at = String::from_utf8_lossy(before).chars().count();
    let end = (at.saturating_sub(LEAD_CHARS) + LINE_CHARS).min(total);
    let start = end - LINE_CHARS;
    let window: String = text.chars().skip(start).take(LINE_CHARS).collect();
    let head = if start > 0 { "…" } else { "" };
    let tail = if end < total { "…" } else { "" };

    if start == 0 {
        return format!("{}{tail}", window.trim_start());
    }

    format!("{head}{window}{tail}")
}

#[derive(Debug, Default)]
pub struct Collector {
    files: Vec<ProjectSearchFile>,
    shown: usize,
    bytes: usize,
    capped: bool,
}

impl Collector {
    /* Stop once one more listed match would break a cap */
    pub fn accept(&mut self, record: Record) -> Flow {
        let text = display_text(&record.text, record.column);
        let hit = ProjectSearchHit {
            line: record.line,
            text,
        };

        if let Some(last) = self
            .files
            .last_mut()
            .filter(|file| file.path == record.path)
        {
            if last.hits.len() >= PER_FILE {
                last.more += 1;
                last.more_capped = last.hits.len() + last.more as usize >= MAX_COUNT;

                return Flow::Continue;
            }

            return self.list(hit, 0, None);
        }

        let cost = record.path.len();

        self.list(hit, cost, Some(record.path))
    }

    fn list(&mut self, hit: ProjectSearchHit, path_cost: usize, new_file: Option<String>) -> Flow {
        let cost = path_cost + hit.text.len() + HIT_OVERHEAD;

        if self.shown >= MAX_SHOWN || self.bytes + cost > MAX_REPLY_BYTES {
            self.capped = true;

            return Flow::Stop;
        }

        self.shown += 1;
        self.bytes += cost;

        if let Some(path) = new_file {
            self.files.push(ProjectSearchFile {
                path,
                hits: Vec::new(),
                more: 0,
                more_capped: false,
            });
        }

        if let Some(last) = self.files.last_mut() {
            last.hits.push(hit);
        }

        Flow::Continue
    }

    pub fn finish(self) -> (Vec<ProjectSearchFile>, bool) {
        (self.files, self.capped)
    }
}

#[cfg(test)]
#[path = "project-search-parse-tests.rs"]
mod tests;
