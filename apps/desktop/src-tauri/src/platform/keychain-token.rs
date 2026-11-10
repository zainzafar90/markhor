use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

const SERVICE: &str = "local.markhor.desktop";
/* errSecItemNotFound */
const NOT_FOUND: i32 = -25300;

pub fn read(origin: &str) -> Result<Option<String>, String> {
    match get_generic_password(SERVICE, origin) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("the {origin} Keychain token is not text")),
        Err(error) if error.code() == NOT_FOUND => Ok(None),
        Err(error) => Err(format!(
            "cannot read the {origin} token from the Keychain (code {})",
            error.code()
        )),
    }
}

pub fn store(origin: &str, token: &str) -> Result<(), String> {
    set_generic_password(SERVICE, origin, token.as_bytes()).map_err(|error| {
        format!(
            "cannot store the {origin} token in the Keychain (code {})",
            error.code()
        )
    })
}

pub fn remove(origin: &str) -> Result<(), String> {
    match delete_generic_password(SERVICE, origin) {
        Ok(()) => Ok(()),
        Err(error) if error.code() == NOT_FOUND => Ok(()),
        Err(error) => Err(format!(
            "cannot remove the {origin} token from the Keychain (code {})",
            error.code()
        )),
    }
}
