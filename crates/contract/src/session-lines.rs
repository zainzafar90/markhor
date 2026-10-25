use std::fs::{File, Metadata};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

pub use crate::session_window::TailWindow;

pub const HEAD_BYTES: u64 = 32 * 1024;
pub const TITLE_TAIL_BYTES: u64 = 16 * 1024;
/* longer lines are images or tool dumps */
pub const LINE_CAP: usize = 4 * 1024 * 1024;
pub const TITLE_CHARS: usize = 100;

/* the first bytes and whether they end on a line */
pub fn head_bytes(path: &Path, cap: u64) -> io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    let length = File::open(path)?.take(cap).read_to_end(&mut bytes)?;
    let complete = (length as u64) < cap || bytes.last() == Some(&b'\n');

    Ok((bytes, complete))
}

/* whole lines from the first bytes; read-only open */
pub fn head_lines(path: &Path, cap: u64) -> io::Result<Vec<String>> {
    let (bytes, complete) = head_bytes(path, cap)?;

    Ok(split_lines(&bytes, false, !complete))
}

/* whole lines from the last bytes; read-only open */
pub fn tail_lines(path: &Path, cap: u64) -> io::Result<Vec<String>> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let start = length.saturating_sub(cap);

    file.seek(SeekFrom::Start(start))?;

    let mut bytes = Vec::new();

    file.take(cap).read_to_end(&mut bytes)?;

    Ok(split_lines(&bytes, start > 0, false))
}

fn split_lines(bytes: &[u8], drop_first: bool, drop_last: bool) -> Vec<String> {
    let mut lines: Vec<&[u8]> = bytes.split(|byte| *byte == b'\n').collect();

    if drop_last || bytes.last() == Some(&b'\n') {
        lines.pop();
    }

    let skip = usize::from(drop_first);

    lines
        .into_iter()
        .skip(skip)
        .filter_map(|line| std::str::from_utf8(line).ok())
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/* streams every line; oversized lines are skipped unread */
pub fn each_line(path: &Path, mut visit: impl FnMut(&str)) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(1 << 16, File::open(path)?);
    let mut line = Vec::new();
    let mut oversized = false;

    loop {
        let chunk = reader.fill_buf()?;

        if chunk.is_empty() {
            break;
        }

        let (part, ended) = match chunk.iter().position(|byte| *byte == b'\n') {
            Some(end) => (&chunk[..end], end + 1),
            None => (chunk, chunk.len()),
        };
        let newline = ended > part.len();

        if !oversized && line.len() + part.len() <= LINE_CAP {
            line.extend_from_slice(part);
        } else {
            oversized = true;
            line.clear();
        }

        reader.consume(ended);

        if newline {
            finish_line(&mut line, &mut oversized, &mut visit);
        }
    }

    finish_line(&mut line, &mut oversized, &mut visit);

    Ok(())
}

fn finish_line(line: &mut Vec<u8>, oversized: &mut bool, visit: &mut impl FnMut(&str)) {
    if !*oversized && let Ok(text) = std::str::from_utf8(line) {
        visit(text);
    }

    line.clear();
    *oversized = false;
}

/* longest prefix within cap, on a char boundary */
pub fn cap_text(text: &str, cap: usize) -> String {
    if text.len() <= cap {
        return text.to_owned();
    }

    let mut end = cap;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text[..end].to_owned()
}

pub fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");

    line.trim().chars().take(TITLE_CHARS).collect()
}

pub fn modified_ms(metadata: &Metadata) -> u64 {
    metadata
        .modified()
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}
