use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};

use crate::acp_sign_in_link::{SignInLink, link_in_line};

/* longer lines are skipped whole */
const LINE_CAP: u64 = 20_000;

/* unread stderr pipe can stall agent */
pub async fn read_links<R>(stderr: R, mut on_link: impl FnMut(SignInLink))
where
    R: AsyncRead + Unpin,
{
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    let mut skipping = false;

    loop {
        line.clear();

        let read = (&mut reader)
            .take(LINE_CAP)
            .read_until(b'\n', &mut line)
            .await;

        match read {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) => {
                tracing::debug!(%error, "sign-in stderr ended");

                return;
            }
        }

        let complete = line.ends_with(b"\n");

        if skipping {
            skipping = !complete;

            continue;
        }

        if !complete && line.len() as u64 >= LINE_CAP {
            skipping = true;

            continue;
        }

        if let Some(link) = std::str::from_utf8(&line).ok().and_then(link_in_line) {
            on_link(link);
        }
    }
}

#[cfg(test)]
#[path = "acp-sign-in-stderr-tests.rs"]
mod tests;
