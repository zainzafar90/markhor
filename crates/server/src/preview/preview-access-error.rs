#[derive(Debug, PartialEq, Eq)]
pub enum AccessError {
    Full,
    Unusable(String),
}

impl std::fmt::Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Full => f.write_str("the preview sign-in table is full"),
            Self::Unusable(reason) => f.write_str(reason),
        }
    }
}
