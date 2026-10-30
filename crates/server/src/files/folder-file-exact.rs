use markhor_contract::folder_files::{FileExact, LineEnding, ReadOnlyReason};
use sha2::{Digest, Sha256};

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

pub struct Classified {
    pub text: String,
    pub exact: FileExact,
    pub reason: Option<ReadOnlyReason>,
}

pub fn hash_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn line_ending(bytes: &[u8]) -> LineEnding {
    let (mut crlf, mut lf, mut lone_cr) = (0, 0, 0);
    let mut at = 0;

    while at < bytes.len() {
        match bytes[at] {
            b'\r' if bytes.get(at + 1) == Some(&b'\n') => {
                crlf += 1;
                at += 1;
            }
            b'\r' => lone_cr += 1,
            b'\n' => lf += 1,
            _ => {}
        }

        at += 1;
    }

    match (crlf, lf, lone_cr) {
        (0, 0, 0) => LineEnding::None,
        (0, _, 0) => LineEnding::Lf,
        (_, 0, 0) => LineEnding::Crlf,
        _ => LineEnding::Mixed,
    }
}

fn unreadable_as_text(bytes: &[u8], ending: LineEnding) -> Option<ReadOnlyReason> {
    if bytes.contains(&0) {
        return Some(ReadOnlyReason::Binary);
    }

    if std::str::from_utf8(bytes).is_err() {
        return Some(ReadOnlyReason::InvalidUtf8);
    }

    (ending == LineEnding::Mixed).then_some(ReadOnlyReason::MixedLineEndings)
}

fn without_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(BOM).unwrap_or(bytes)
}

/* hash is the caller's, of these same bytes */
pub fn convention_of(bytes: &[u8], hash: String) -> FileExact {
    FileExact {
        hash,
        line_ending: line_ending(without_bom(bytes)),
        bom: bytes.starts_with(BOM),
    }
}

/* the hash must vouch for every byte */
pub fn classify(bytes: &[u8]) -> Classified {
    let exact = convention_of(bytes, hash_hex(bytes));
    let body = without_bom(bytes);
    let decoded = String::from_utf8_lossy(body);
    let text = match exact.line_ending {
        LineEnding::Crlf => decoded.replace("\r\n", "\n"),
        _ => decoded.into_owned(),
    };

    Classified {
        text,
        reason: unreadable_as_text(body, exact.line_ending),
        exact,
    }
}

pub fn encode(text: &str, on_disk: &FileExact) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() + BOM.len());

    if on_disk.bom {
        bytes.extend_from_slice(BOM);
    }

    if on_disk.line_ending == LineEnding::Crlf {
        bytes.extend_from_slice(text.replace("\r\n", "\n").replace('\n', "\r\n").as_bytes());
    } else {
        bytes.extend_from_slice(text.as_bytes());
    }

    bytes
}

#[cfg(test)]
#[path = "folder-file-exact-tests.rs"]
mod tests;
