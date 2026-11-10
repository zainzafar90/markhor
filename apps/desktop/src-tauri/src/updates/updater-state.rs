use serde::Serialize;

const NOTES_MAX: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateState {
    NotSetUp,
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
        notes: Option<String>,
    },
    Downloading {
        version: String,
    },
    Ready {
        version: String,
    },
    Failed {
        reason: String,
    },
}

pub fn can_check(state: &UpdateState) -> Result<(), String> {
    match state {
        UpdateState::Checking | UpdateState::Downloading { .. } => {
            Err("an update is already in progress".to_owned())
        }
        UpdateState::Ready { .. } => Err("restart to finish the update".to_owned()),
        _ => Ok(()),
    }
}

/* only an offered update may be downloaded */
pub fn begin_download(state: &UpdateState) -> Result<UpdateState, String> {
    match state {
        UpdateState::Available { version, .. } => Ok(UpdateState::Downloading {
            version: version.clone(),
        }),
        _ => Err("there is no update to install".to_owned()),
    }
}

pub fn finish_check(found: Result<Option<(String, Option<String>)>, String>) -> UpdateState {
    match found {
        Ok(None) => UpdateState::UpToDate,
        Ok(Some((version, notes))) => UpdateState::Available {
            version,
            notes: notes
                .map(|text| trim_notes(&text))
                .filter(|t| !t.is_empty()),
        },
        Err(reason) => failed("Could not check for updates", &reason),
    }
}

pub fn finish_download(version: &str, done: Result<(), String>) -> UpdateState {
    match done {
        Ok(()) => UpdateState::Ready {
            version: version.to_owned(),
        },
        Err(reason) => failed("Could not install the update", &reason),
    }
}

pub fn failed(what: &str, reason: &str) -> UpdateState {
    UpdateState::Failed {
        reason: format!("{what}: {}", reason.trim()),
    }
}

fn trim_notes(text: &str) -> String {
    text.trim().chars().take(NOTES_MAX).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn available() -> UpdateState {
        UpdateState::Available {
            version: "0.2.0".to_owned(),
            notes: None,
        }
    }

    #[test]
    fn busy_and_ready_states_refuse_a_new_check() {
        assert!(can_check(&UpdateState::Checking).is_err());
        assert!(
            can_check(&UpdateState::Downloading {
                version: "1".into()
            })
            .is_err()
        );
        assert!(
            can_check(&UpdateState::Ready {
                version: "1".into()
            })
            .is_err()
        );
        assert!(can_check(&UpdateState::UpToDate).is_ok());
        assert!(can_check(&available()).is_ok());
    }

    #[test]
    fn download_starts_only_from_available() {
        assert_eq!(
            begin_download(&available()),
            Ok(UpdateState::Downloading {
                version: "0.2.0".into()
            })
        );
        assert!(begin_download(&UpdateState::Idle).is_err());
        assert!(begin_download(&UpdateState::UpToDate).is_err());
    }

    #[test]
    fn check_results_map_to_states() {
        assert_eq!(finish_check(Ok(None)), UpdateState::UpToDate);
        assert!(matches!(
            finish_check(Err("offline".into())),
            UpdateState::Failed { .. }
        ));

        let notes = Some(format!("  {}  ", "x".repeat(5000)));
        let UpdateState::Available { notes, .. } = finish_check(Ok(Some(("1".into(), notes))))
        else {
            panic!("expected available");
        };

        assert_eq!(notes.map(|text| text.len()), Some(NOTES_MAX));
        assert_eq!(
            finish_check(Ok(Some(("1".into(), Some("  ".into()))))),
            UpdateState::Available {
                version: "1".into(),
                notes: None
            }
        );
    }

    #[test]
    fn download_results_map_to_states() {
        assert_eq!(
            finish_download("2", Ok(())),
            UpdateState::Ready {
                version: "2".into()
            }
        );
        assert!(matches!(
            finish_download("2", Err("bad signature".into())),
            UpdateState::Failed { reason } if reason.contains("bad signature")
        ));
    }
}
