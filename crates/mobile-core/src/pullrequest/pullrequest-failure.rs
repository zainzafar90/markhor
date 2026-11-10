use crate::ffi::ffi_error::CoreError;

fn plain_message(code: &str) -> Option<&'static str> {
    match code {
        "gh_missing" => Some(
            "The GitHub CLI (gh) isn't installed on the host computer. Install it there, then try again.",
        ),
        "gh_logged_out" => Some(
            "The GitHub CLI isn't logged in on the host computer. Run gh auth login there, then try again.",
        ),
        "gh_rate_limited" => {
            Some("GitHub is rate limiting the host computer. Try again after the reset time.")
        }
        "gh_timeout" => {
            Some("GitHub took too long, so the outcome is unknown. Check again in a moment.")
        }
        _ => None,
    }
}

/* same words the web shows for gh failures */
pub fn plain(error: CoreError) -> CoreError {
    match error {
        CoreError::Rejected {
            status,
            code,
            message,
            retry_after_ms,
        } => {
            let message = plain_message(&code).map_or(message, str::to_owned);

            CoreError::Rejected {
                status,
                code,
                message,
                retry_after_ms,
            }
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected(code: &str) -> CoreError {
        CoreError::Rejected {
            status: 424,
            code: code.to_owned(),
            message: "raw".to_owned(),
            retry_after_ms: None,
        }
    }

    fn message_of(error: CoreError) -> String {
        match error {
            CoreError::Rejected { message, .. } => message,
            other => panic!("not rejected: {other}"),
        }
    }

    #[test]
    fn gh_codes_get_the_web_wording() {
        assert!(message_of(plain(rejected("gh_missing"))).contains("isn't installed"));
        assert!(message_of(plain(rejected("gh_logged_out"))).contains("isn't logged in"));
    }

    #[test]
    fn other_failures_keep_their_message() {
        assert_eq!(message_of(plain(rejected("not_found"))), "raw");
        assert!(matches!(plain(CoreError::Unpaired), CoreError::Unpaired));
    }
}
