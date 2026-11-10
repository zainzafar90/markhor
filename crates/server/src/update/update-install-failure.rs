use std::path::Path;

use crate::update::download::DownloadError;
use crate::update::state::Refusal;

#[derive(Debug)]
pub enum Failure {
    Download(DownloadError),
    ChecksumFile,
    Signature,
    Disk,
    LowDisk(String),
    Keep(String),
    Unpack,
    NotNewer,
    RunsActive(usize),
    Unsettled,
    Launch,
    Installer(Option<i32>),
    NoRestart,
}

impl Failure {
    pub fn message(&self, log: &Path) -> String {
        match self {
            Self::Download(DownloadError::Checksum) | Self::ChecksumFile => {
                "The download did not match its checksum; nothing was installed".into()
            }
            Self::Signature => {
                "The update is not signed with this build's key; nothing was installed".into()
            }
            Self::Download(DownloadError::Disk) | Self::Disk => {
                "Could not write the update to the data folder; nothing was installed".into()
            }
            Self::Download(_) => {
                "Could not download the update. Check the connection and try again".into()
            }
            Self::LowDisk(message) => message.clone(),
            Self::Keep(error) => {
                format!(
                    "Could not keep this version to roll back to ({error}); nothing was installed"
                )
            }
            Self::Unpack | Self::NotNewer => {
                "The downloaded package is not a newer Markhor; nothing was installed".into()
            }
            Self::RunsActive(count) => Refusal::RunsActive(*count).message(),
            Self::Unsettled => {
                "The last update has not settled yet. Restart Markhor, then update".into()
            }
            Self::Launch => "Could not start the installer; nothing was installed".into(),
            Self::Installer(Some(code)) => format!(
                "The installer stopped (exit {code}) before restarting Markhor. See {}",
                log.display()
            ),
            Self::Installer(None) => format!(
                "The installer was killed before it restarted Markhor. See {}",
                log.display()
            ),
            Self::NoRestart => {
                "The installer finished but Markhor did not restart. Restart it".into()
            }
        }
    }
}
