use crate::mobile::state::Pairing;

const UNAVAILABLE: &str =
    "Secure credential storage is unavailable on this platform. Pairing is disabled.";

pub fn read_pairing() -> Result<Option<Pairing>, String> {
    Err(UNAVAILABLE.to_owned())
}

pub fn save_pairing(_pairing: &Pairing) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}

pub fn restore_pairing(_pairing: Option<&Pairing>) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_platform_storage_is_explicitly_unavailable() {
        assert!(read_pairing().err().unwrap().contains("unavailable"));
        assert!(
            save_pairing(&Pairing {
                origin: "https://server.test".to_owned(),
                token: Some("token".to_owned())
            })
            .unwrap_err()
            .contains("Pairing is disabled")
        );
        assert!(
            restore_pairing(None)
                .unwrap_err()
                .contains("Pairing is disabled")
        );
    }
}
