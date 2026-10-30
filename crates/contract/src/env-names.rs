use std::env::VarError;
use std::ffi::OsString;

const PREFIX: &str = "MARKHOR_";

pub fn is_reserved(name: &str) -> bool {
    name.starts_with(PREFIX)
}

pub fn var_os(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

pub fn var(name: &str) -> Result<String, VarError> {
    std::env::var(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_markhor_prefix_is_reserved() {
        assert!(is_reserved("MARKHOR_TOKEN"));
        assert!(!is_reserved("HOME"));
    }
}
