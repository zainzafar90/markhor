use std::time::Duration;

use markhor_contract::antigravity::AntigravityProblem;

use crate::antigravity::pin::Unsupported;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InstallError {
    #[error(transparent)]
    Unsupported(#[from] Unsupported),
    #[error("download failed")]
    Download,
    #[error("download timed out")]
    TimedOut,
    #[error("download is larger than the limit")]
    TooLarge,
    #[error("download does not match the pinned checksum")]
    ChecksumMismatch,
    #[error("archive is not a safe Antigravity release")]
    Archive,
    #[error("could not write to the data folder")]
    Disk,
    #[error("install was cancelled")]
    Cancelled,
}

impl InstallError {
    /* log classes: never raw network or file text */
    pub fn class(&self) -> &'static str {
        match self {
            Self::Unsupported(_) => "unsupported",
            Self::Download => "download",
            Self::TimedOut => "timed-out",
            Self::TooLarge => "too-large",
            Self::ChecksumMismatch => "checksum",
            Self::Archive => "archive",
            Self::Disk => "disk",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn problem(&self) -> Option<AntigravityProblem> {
        match self {
            Self::Unsupported(_) | Self::Cancelled => None,
            Self::Download | Self::TimedOut | Self::TooLarge => {
                Some(AntigravityProblem::DownloadFailed)
            }
            Self::ChecksumMismatch => Some(AntigravityProblem::ChecksumMismatch),
            Self::Archive => Some(AntigravityProblem::ArchiveInvalid),
            Self::Disk => Some(AntigravityProblem::DiskFailed),
        }
    }
}

impl From<std::io::Error> for InstallError {
    fn from(_: std::io::Error) -> Self {
        Self::Disk
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_archive: u64,
    pub max_unpacked: u64,
    pub max_entries: usize,
    /* no bytes for this long: the link is dead */
    pub stall: Duration,
    pub total: Duration,
    pub connect: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_archive: 768 * 1024 * 1024,
            max_unpacked: 2 * 1024 * 1024 * 1024,
            max_entries: 4_096,
            stall: Duration::from_secs(60),
            total: Duration::from_secs(30 * 60),
            connect: Duration::from_secs(30),
        }
    }
}
