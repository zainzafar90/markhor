use tokio::io::{AsyncRead, AsyncReadExt};

use crate::git::redact::redact;

pub const STDERR_KEPT: usize = 4096;
/* read past the kept cap so a credential there is redacted first */
const STDERR_SCANNED: usize = STDERR_KEPT * 2;

/* redacts, then keeps the first bytes; reads on so git never blocks */
pub async fn drain(mut stderr: impl AsyncRead + Unpin) -> String {
    let mut kept = Vec::new();
    let mut buffer = [0u8; 1024];

    while let Ok(count) = stderr.read(&mut buffer).await {
        if count == 0 {
            break;
        }

        let room = STDERR_SCANNED.saturating_sub(kept.len());

        kept.extend_from_slice(&buffer[..count.min(room)]);
    }

    let redacted = redact(String::from_utf8_lossy(&kept).trim());

    truncate_at_boundary(redacted, STDERR_KEPT)
}

fn truncate_at_boundary(mut text: String, max: usize) -> String {
    let mut end = max.min(text.len());

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);

    text
}
