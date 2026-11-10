use std::ffi::OsString;
use std::path::Path;

/* matches the web attachment image cap */
pub const MAX_CAPTURE_BYTES: u64 = 10 * 1024 * 1024;

pub const PERMISSION_OFF: &str =
    "Screen recording permission is off. Turn it on in System Settings, Privacy & Security.";

/* user picks window; silent */
pub fn capture_args(output: &Path) -> Vec<OsString> {
    ["-i", "-w", "-x", "-t", "png"]
        .iter()
        .map(OsString::from)
        .chain([output.as_os_str().to_owned()])
        .collect()
}

pub struct Finished {
    pub exited_ok: bool,
    pub stderr: String,
    /* None when screencapture wrote no file */
    pub file_bytes: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Cancelled,
    Taken,
}

/* no file after exit 0: cancelled */
pub fn read_outcome(done: &Finished) -> Result<Outcome, String> {
    if !done.exited_ok {
        let lower = done.stderr.to_lowercase();

        return Err(
            if lower.contains("permission") || lower.contains("not permitted") {
                PERMISSION_OFF.to_owned()
            } else {
                "The screenshot could not be taken.".to_owned()
            },
        );
    }

    match done.file_bytes {
        None => Ok(Outcome::Cancelled),
        Some(0) => Err("The screenshot came back empty.".to_owned()),
        Some(bytes) if bytes > MAX_CAPTURE_BYTES => {
            Err("That screenshot is too large to attach.".to_owned())
        }
        Some(_) => Ok(Outcome::Taken),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(exited_ok: bool, stderr: &str, file_bytes: Option<u64>) -> Finished {
        Finished {
            exited_ok,
            stderr: stderr.to_owned(),
            file_bytes,
        }
    }

    #[test]
    fn arguments_pick_one_window_and_end_with_the_output_path() {
        let args = capture_args(Path::new("/tmp/a/shot.png"));

        assert_eq!(args[..2], ["-i", "-w"]);
        assert_eq!(args.last().unwrap(), "/tmp/a/shot.png");
    }

    #[test]
    fn no_file_after_a_clean_exit_is_a_cancel() {
        assert_eq!(read_outcome(&done(true, "", None)), Ok(Outcome::Cancelled));
    }

    #[test]
    fn a_file_inside_the_cap_is_taken() {
        assert_eq!(
            read_outcome(&done(true, "", Some(1024))),
            Ok(Outcome::Taken)
        );
        assert_eq!(
            read_outcome(&done(true, "", Some(MAX_CAPTURE_BYTES))),
            Ok(Outcome::Taken)
        );
    }

    #[test]
    fn oversize_and_empty_files_fail_in_plain_words() {
        assert!(read_outcome(&done(true, "", Some(MAX_CAPTURE_BYTES + 1))).is_err());
        assert!(read_outcome(&done(true, "", Some(0))).is_err());
    }

    #[test]
    fn a_failed_exit_names_permission_only_when_the_tool_says_so() {
        let denied = read_outcome(&done(false, "screencapture: not permitted", None));
        let other = read_outcome(&done(false, "boom", None));

        assert_eq!(denied, Err(PERMISSION_OFF.to_owned()));
        assert_ne!(other, Err(PERMISSION_OFF.to_owned()));
        assert!(other.is_err());
    }
}
