use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_redact::without_secrets;

const HIDDEN: &str = "[hidden]";

pub fn without_values(text: &str, secrets: &[&str]) -> String {
    secrets
        .iter()
        .filter(|secret| !secret.is_empty())
        .fold(text.to_owned(), |shown, secret| {
            shown.replace(secret, HIDDEN)
        })
}

pub fn clean(text: String, secrets: &[&str]) -> String {
    without_values(&without_secrets(&text), secrets)
}

pub fn scrub(error: CoreError, secrets: &[&str]) -> CoreError {
    match error {
        CoreError::Invalid { reason } => CoreError::Invalid {
            reason: clean(reason, secrets),
        },
        CoreError::Offline { reason } => CoreError::Offline {
            reason: clean(reason, secrets),
        },
        CoreError::RunChanged => CoreError::RunChanged,
        CoreError::Cancelled => CoreError::Cancelled,
        CoreError::Internal { reason } => CoreError::Internal {
            reason: clean(reason, secrets),
        },
        CoreError::Storage { transient, reason } => CoreError::Storage {
            transient,
            reason: clean(reason, secrets),
        },
        CoreError::Rejected {
            status,
            code,
            message,
            retry_after_ms,
        } => CoreError::Rejected {
            status,
            code,
            message: clean(message, secrets),
            retry_after_ms,
        },
        other @ (CoreError::Unpaired | CoreError::NotPending) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_token_is_removed_even_without_a_label() {
        let shown = without_values("server said abc123XYZ is bad", &["abc123XYZ"]);

        assert_eq!(shown, "server said [hidden] is bad");
    }

    #[test]
    fn every_text_field_of_an_error_is_scrubbed() {
        let rejected = CoreError::Rejected {
            status: 400,
            code: "invalid".into(),
            message: "bad code pc-777 and token tk-888".into(),
            retry_after_ms: None,
        };

        let shown = scrub(rejected, &["pc-777", "tk-888"]).to_string();

        assert!(!shown.contains("pc-777") && !shown.contains("tk-888"));

        for error in [
            CoreError::Offline {
                reason: "tk-888".into(),
            },
            CoreError::Invalid {
                reason: "tk-888".into(),
            },
            CoreError::Internal {
                reason: "tk-888".into(),
            },
            CoreError::Storage {
                transient: true,
                reason: "tk-888".into(),
            },
        ] {
            assert!(!scrub(error, &["tk-888"]).to_string().contains("tk-888"));
        }
    }

    #[test]
    fn an_empty_secret_never_blanks_the_text() {
        assert_eq!(without_values("keep me", &[""]), "keep me");
    }
}
