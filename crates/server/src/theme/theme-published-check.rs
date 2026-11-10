use markhor_contract::published_theme::{
    MAX_THEME_LABEL_CHARS, PublishedThemeBody, THEME_ROLE_NAMES,
};

use crate::op_error::OpError;

fn is_hex_colour(value: &str) -> bool {
    let digits = value.strip_prefix('#').unwrap_or("");

    matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn check_label(label: &str) -> Result<(), OpError> {
    let chars = label.chars().count();

    if label.trim() != label || chars == 0 || chars > MAX_THEME_LABEL_CHARS {
        return Err(OpError::invalid(format!(
            "a theme name is 1 to {MAX_THEME_LABEL_CHARS} characters with no edge spaces"
        )));
    }

    if label.chars().any(char::is_control) {
        return Err(OpError::invalid("a theme name has no control characters"));
    }

    Ok(())
}

/* input from a device: exact role set, hex only */
pub fn check_theme(theme: &PublishedThemeBody) -> Result<(), OpError> {
    check_label(&theme.label)?;

    if let Some(unknown) = theme
        .colors
        .keys()
        .find(|key| !THEME_ROLE_NAMES.contains(&key.as_str()))
    {
        return Err(OpError::invalid(format!(
            "unknown theme role {}",
            unknown.chars().take(40).collect::<String>()
        )));
    }

    for role in THEME_ROLE_NAMES {
        match theme.colors.get(role) {
            None => return Err(OpError::invalid(format!("theme role {role} is missing"))),
            Some(value) if !is_hex_colour(value) => {
                return Err(OpError::invalid(format!(
                    "theme role {role} must be a hex colour"
                )));
            }
            Some(_) => {}
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use markhor_contract::published_theme::ThemeScheme;

    use super::*;

    fn theme() -> PublishedThemeBody {
        PublishedThemeBody {
            label: "Dusk".to_owned(),
            scheme: ThemeScheme::Dark,
            colors: THEME_ROLE_NAMES
                .iter()
                .map(|role| ((*role).to_owned(), "#1a2b3c".to_owned()))
                .collect(),
        }
    }

    #[test]
    fn a_full_theme_passes_and_all_hex_lengths_are_accepted() {
        let mut one = theme();

        for value in ["#abc", "#abcd", "#aabbcc", "#AABBCCDD"] {
            one.colors.insert("bg".to_owned(), value.to_owned());
            assert!(check_theme(&one).is_ok(), "{value}");
        }
    }

    #[test]
    fn colour_syntax_other_than_hex_is_refused() {
        for value in [
            "red",
            "#12",
            "#12345",
            "#ggg",
            "rgb(0,0,0)",
            "url(x)",
            "#abc;",
        ] {
            let mut one = theme();

            one.colors.insert("bg".to_owned(), value.to_owned());
            assert!(check_theme(&one).is_err(), "{value}");
        }
    }

    #[test]
    fn unknown_and_missing_roles_are_refused() {
        let mut extra = theme();
        let mut missing = theme();

        extra.colors.insert("evil".to_owned(), "#000".to_owned());
        missing.colors.remove("text");

        assert!(check_theme(&extra).is_err());
        assert!(check_theme(&missing).is_err());
        assert!(
            check_theme(&PublishedThemeBody {
                colors: BTreeMap::new(),
                ..theme()
            })
            .is_err()
        );
    }

    #[test]
    fn labels_are_bounded_and_clean() {
        for label in ["", " pad", "x".repeat(61).as_str(), "a\nb"] {
            let one = PublishedThemeBody {
                label: label.to_owned(),
                ..theme()
            };

            assert!(check_theme(&one).is_err(), "{label:?}");
        }
    }
}
