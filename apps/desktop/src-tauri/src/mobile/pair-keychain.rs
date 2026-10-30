use security_framework::access_control::{ProtectionMode, SecAccessControl};
use security_framework::passwords::{
    PasswordOptions, get_generic_password, set_generic_password_options,
};

use crate::mobile::record::{decode, encode};
use crate::mobile::state::Pairing;

const SERVICE: &str = "local.markhor.mobile";
const PAIRING_ACCOUNT: &str = "pairing-v2";
const WEBSITE_DATA_CLEANED: &str = "website-data-cleaned-v1";

fn read(account: &str) -> Result<Option<String>, String> {
    match get_generic_password(SERVICE, account) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| "The saved pairing is not valid text.".to_owned()),
        Err(error) if error.code() == -25300 => Ok(None),
        Err(error) => Err(format!("keychain read failed (code {})", error.code())),
    }
}

fn write(account: &str, value: &str) -> Result<(), String> {
    let access = SecAccessControl::create_with_protection(
        Some(ProtectionMode::AccessibleAfterFirstUnlock),
        0,
    )
    .map_err(|error| format!("keychain access setup failed (code {})", error.code()))?;
    let mut options = PasswordOptions::new_generic_password(SERVICE, account);

    options.set_access_control(access);
    set_generic_password_options(value.as_bytes(), options)
        .map_err(|error| format!("keychain write failed (code {})", error.code()))
}

pub fn prepare_pairing_storage(_gate: &std::sync::Mutex<()>) -> Result<(), String> {
    Ok(())
}

pub fn read_pairing() -> Result<Option<Pairing>, String> {
    if let Some(saved) = read(PAIRING_ACCOUNT)? {
        return decode(&saved);
    }

    let Some(origin) = read("paired-server")? else {
        return Ok(None);
    };
    let token = read(&origin)?;

    Ok(Some(Pairing { origin, token }))
}

pub fn save_pairing(pairing: &Pairing) -> Result<(), String> {
    restore_pairing(Some(pairing))
}

pub fn restore_pairing(pairing: Option<&Pairing>) -> Result<(), String> {
    let saved = encode(pairing)?;

    write(PAIRING_ACCOUNT, &saved)
}

pub fn website_data_cleaned() -> Result<bool, String> {
    Ok(read(WEBSITE_DATA_CLEANED)?.as_deref() == Some("1"))
}

pub fn mark_website_data_cleaned() -> Result<(), String> {
    write(WEBSITE_DATA_CLEANED, "1")
}
