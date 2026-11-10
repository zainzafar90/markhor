use std::fmt;

use crate::remote::argv::{EXIT_MISSING, EXIT_NOT_INSTALLED, EXIT_NOT_READY};

const STDERR_TAIL_CHARS: usize = 400;

#[derive(Debug, PartialEq, Eq)]
pub enum RemoteError {
    Unreachable(String),
    AuthRefused(String),
    MarkhorMissing,
    NotInstalled,
    NotReady,
    PortBusy,
    TimedOut,
    Other(String),
}

impl fmt::Display for RemoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(detail) => write!(f, "host unreachable: {detail}"),
            Self::AuthRefused(detail) => write!(
                f,
                "ssh refused the login (it must work without a prompt, use your agent): {detail}"
            ),
            Self::MarkhorMissing => {
                f.write_str("markhor is not installed on the host (not found on its PATH)")
            }
            Self::NotInstalled => f.write_str(
                "markhor is not installed as a service on the host; run its installer first",
            ),
            Self::NotReady => {
                f.write_str("started the markhor service on the host but it did not come up")
            }
            Self::PortBusy => f.write_str("local port was taken; run the command again"),
            Self::TimedOut => f.write_str("ssh timed out"),
            Self::Other(detail) => write!(f, "ssh failed: {detail}"),
        }
    }
}

fn tail(stderr: &str) -> String {
    let text = stderr.trim();
    let skip = text.chars().count().saturating_sub(STDERR_TAIL_CHARS);

    text.chars().skip(skip).collect()
}

pub fn classify(code: Option<i32>, stderr: &str) -> RemoteError {
    let lower = stderr.to_lowercase();
    let has = |needle: &str| lower.contains(needle);

    match code {
        Some(EXIT_MISSING) => RemoteError::MarkhorMissing,
        Some(EXIT_NOT_INSTALLED) => RemoteError::NotInstalled,
        Some(EXIT_NOT_READY) => RemoteError::NotReady,
        _ if has("permission denied") || has("authentication failed") => {
            RemoteError::AuthRefused(tail(stderr))
        }
        _ if has("address already in use") || has("cannot listen to port") => RemoteError::PortBusy,
        _ if has("could not resolve")
            || has("timed out")
            || has("connection refused")
            || has("no route to host")
            || has("network is unreachable") =>
        {
            RemoteError::Unreachable(tail(stderr))
        }
        _ => RemoteError::Other(tail(stderr)),
    }
}
