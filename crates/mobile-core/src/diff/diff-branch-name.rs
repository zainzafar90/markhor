use crate::ffi::ffi_error::CoreError;

/* the server's own cap, in characters */
pub const NAME_CAP: usize = 200;

/* mirrors the server's own checks */
pub fn branch_name(text: &str) -> Result<String, CoreError> {
    let name = text.trim();

    if name.is_empty() {
        return Err(CoreError::invalid("the branch name is empty"));
    }

    let bad = name.chars().nth(NAME_CAP).is_some()
        || name.starts_with('-')
        || name.contains("@{")
        || name.chars().any(|c| c.is_control() || c.is_whitespace());

    if bad {
        return Err(CoreError::invalid("that is not a usable branch name"));
    }

    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_name_is_refused() {
        assert!(branch_name(" \n ").is_err());
    }

    #[test]
    fn name_is_trimmed() {
        assert_eq!(branch_name("  feat/x \n").unwrap(), "feat/x");
    }

    #[test]
    fn inner_space_control_and_option_like_are_refused() {
        for bad in ["a b", "a\tb", "a\0b", "-x", "a@{1}"] {
            assert!(branch_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn length_cap_is_inclusive() {
        assert!(branch_name(&"x".repeat(NAME_CAP)).is_ok());
        assert!(branch_name(&"x".repeat(NAME_CAP + 1)).is_err());
    }
}
