/* in-process only; Debug never prints values */
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ProjectEnv {
    pairs: Vec<(String, String)>,
    hidden: Vec<String>,
}

impl ProjectEnv {
    /* hidden: resolved secrets to mask in output */
    pub fn new(pairs: Vec<(String, String)>, hidden: Vec<String>) -> Self {
        Self { pairs, hidden }
    }

    pub fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.pairs.iter().map(|(n, v)| (n.as_str(), v.as_str()))
    }

    pub fn hidden(&self) -> &[String] {
        &self.hidden
    }
}

impl std::fmt::Debug for ProjectEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.pairs().map(|(name, _)| name).collect();

        f.debug_struct("ProjectEnv").field("names", &names).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectEnv;

    #[test]
    fn debug_shows_names_only() {
        let env = ProjectEnv::new(
            vec![("TOKEN".into(), "s3cret".into())],
            vec!["s3cret".into()],
        );

        assert!(!format!("{env:?}").contains("s3cret"));
        assert!(format!("{env:?}").contains("TOKEN"));
    }
}
