use security_framework::passwords::{get_generic_password, set_generic_password};

/* only used when keychain_tokens is on */
const SERVICE: &str = "local.markhor.desktop";

pub fn read(origin: &str) -> Option<String> {
    match get_generic_password(SERVICE, origin) {
        Ok(bytes) => String::from_utf8(bytes).ok(),
        Err(error) => {
            log::info!("no keychain token for {origin}: {}", error.code());
            None
        }
    }
}

pub fn store(origin: &str, token: &str) {
    if let Err(error) = set_generic_password(SERVICE, origin, token.as_bytes()) {
        log::warn!(
            "cannot store the {origin} token in the keychain: {}",
            error.code()
        );
    }
}
