use std::time::Duration;

/* messages name the variable, never the value */
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SecretError {
    #[error("{name}: the 1Password reference is not a valid op://vault/item/field reference")]
    BadReference { name: String },
    #[error("{name}: the 1Password CLI (op) is not installed")]
    NotInstalled { name: String },
    #[error("{name}: 1Password did not answer within {} seconds, try again", .waited.as_secs())]
    TimedOut { name: String, waited: Duration },
    #[error(
        "{name}: 1Password could not read it (op exited with {code}), check you are signed in"
    )]
    Refused { name: String, code: String },
    #[error("{name}: 1Password returned an empty or unreadable value")]
    Unusable { name: String },
    #[error("{name}: the 1Password CLI could not be started: {kind}")]
    Spawn { name: String, kind: String },
}

impl SecretError {
    /* only a timeout is worth retrying */
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::TimedOut { .. })
    }
}
