/* Derived from Zeron (MIT, © 2026 Wing) */
uniffi::setup_scaffolding!("zenro_core");

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("internal error: {reason}")]
    Internal { reason: String },
}

#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_the_package_version() {
        assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn error_names_its_reason() {
        let error = CoreError::Internal {
            reason: "boom".into(),
        };

        assert_eq!(error.to_string(), "internal error: boom");
    }
}
