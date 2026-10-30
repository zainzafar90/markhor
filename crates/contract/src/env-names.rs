use std::env::VarError;
use std::ffi::OsString;

const CURRENT_PREFIX: &str = "MARKHOR_";
const LEGACY_PREFIX: &str = "ZENRO_";

pub fn legacy_name(name: &str) -> Option<String> {
    name.strip_prefix(CURRENT_PREFIX)
        .map(|rest| format!("{LEGACY_PREFIX}{rest}"))
}

pub fn is_reserved(name: &str) -> bool {
    name.starts_with(CURRENT_PREFIX) || name.starts_with(LEGACY_PREFIX)
}

pub fn var_os(name: &str) -> Option<OsString> {
    lookup(name, |key| std::env::var_os(key))
}

pub fn var(name: &str) -> Result<String, VarError> {
    match var_os(name) {
        Some(value) => value.into_string().map_err(VarError::NotUnicode),
        None => Err(VarError::NotPresent),
    }
}

fn lookup(name: &str, get: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    get(name).or_else(|| legacy_name(name).and_then(|old| get(&old)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        |key| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn the_new_name_wins_over_the_old_one() {
        let get = env(&[("MARKHOR_X", "new"), ("ZENRO_X", "old")]);

        assert_eq!(lookup("MARKHOR_X", get), Some(OsString::from("new")));
    }

    #[test]
    fn the_old_name_is_read_when_the_new_one_is_absent() {
        let get = env(&[("ZENRO_X", "old")]);

        assert_eq!(lookup("MARKHOR_X", get), Some(OsString::from("old")));
    }

    #[test]
    fn neither_name_set_reads_nothing() {
        assert_eq!(lookup("MARKHOR_X", env(&[("OTHER", "1")])), None);
    }

    #[test]
    fn names_without_the_prefix_have_no_old_spelling() {
        assert_eq!(legacy_name("PATH"), None);
        assert!(is_reserved("ZENRO_TOKEN") && is_reserved("MARKHOR_TOKEN"));
        assert!(!is_reserved("HOME"));
    }
}
