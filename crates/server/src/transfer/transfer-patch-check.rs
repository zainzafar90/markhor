use zenro_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* what one move may write: literals, the patch and every file it touches */
pub const MAX_OUTPUT_BYTES: u64 = 200 * 1024 * 1024;
const KIND_MASK: u32 = 0o170_000;
const SYMLINK: u32 = 0o120_000;
const GITLINK: u32 = 0o160_000;
/* the sender never renames or copies, so any of these makes new output from old files */
const DERIVING: [&[u8]; 6] = [
    b"rename from ",
    b"rename to ",
    b"copy from ",
    b"copy to ",
    b"similarity index ",
    b"dissimilarity index ",
];

pub fn refused(why: &str) -> OpError {
    OpError::rejected(ErrorCode::MoveRefused, why)
}

/* a mode git would write; links and submodules never arrive in a patch */
fn plain_mode(text: &[u8]) -> bool {
    let parsed = std::str::from_utf8(text)
        .ok()
        .and_then(|text| u32::from_str_radix(text.trim_end_matches('\r'), 8).ok());

    parsed.is_some_and(|mode| !matches!(mode & KIND_MASK, SYMLINK | GITLINK))
}

fn literal_size(line: &[u8]) -> Option<u64> {
    let digits = line.strip_prefix(b"literal ")?;

    std::str::from_utf8(digits).ok()?.trim_end().parse().ok()
}

/* every line, so a header git reads cannot hide; extra matches only refuse */
pub fn scan_patch(patch: &[u8]) -> Result<u64, OpError> {
    let mut expanded = 0_u64;

    for line in patch.split(|byte| *byte == b'\n') {
        let mode = line
            .strip_prefix(b"new file mode ")
            .or_else(|| line.strip_prefix(b"new mode "))
            .or_else(|| {
                let rest = line.strip_prefix(b"index ")?;
                let mut words = rest.split(|byte| *byte == b' ');

                words.nth(1)
            });

        if mode.is_some_and(|mode| !plain_mode(mode)) {
            return Err(refused(
                "The uncommitted changes add a link or submodule, which a move does not carry",
            ));
        }

        if DERIVING.iter().any(|header| line.starts_with(header)) {
            return Err(refused(
                "The uncommitted changes copy or rename a file, which a move does not carry",
            ));
        }

        /* a delta's result size hides inside its deflated stream */
        if line.starts_with(b"delta ") {
            return Err(refused(
                "A changed binary file travels as a delta there; commit it first",
            ));
        }

        expanded = expanded.saturating_add(literal_size(line).unwrap_or(0));
    }

    match expanded > MAX_OUTPUT_BYTES {
        true => Err(refused("The uncommitted binary changes are too large")),
        false => Ok(expanded),
    }
}

#[cfg(test)]
#[path = "transfer-patch-check-tests.rs"]
mod tests;
