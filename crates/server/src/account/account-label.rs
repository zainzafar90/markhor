use markhor_contract::account::MAX_LABEL_CHARS;

use crate::op_error::OpError;

/* a label is shown and typed back; no control characters */
pub fn clean_label(text: &str) -> Result<String, OpError> {
    let label = text.trim();

    if label.is_empty() {
        return Err(OpError::invalid("an account needs a name"));
    }

    if label.chars().count() > MAX_LABEL_CHARS {
        return Err(OpError::invalid(format!(
            "an account name has at most {MAX_LABEL_CHARS} characters"
        )));
    }

    if label.chars().any(char::is_control) {
        return Err(OpError::invalid(
            "an account name cannot hold control characters",
        ));
    }

    Ok(label.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_trimmed_and_kept_as_typed() {
        assert_eq!(clean_label("  Work (team) ").unwrap(), "Work (team)");
    }

    #[test]
    fn an_empty_long_or_control_label_is_refused() {
        assert!(clean_label("   ").is_err());
        assert!(clean_label(&"x".repeat(41)).is_err());
        assert!(clean_label("a\nb").is_err());
        assert!(clean_label(&"x".repeat(40)).is_ok());
    }
}
