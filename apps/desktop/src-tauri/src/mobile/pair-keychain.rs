use security_framework::access_control::{ProtectionMode, SecAccessControl};
use security_framework::passwords::{
    PasswordOptions, delete_generic_password, get_generic_password, set_generic_password_options,
};

const SERVICE: &str = "local.zenro.mobile";
const SERVER_ACCOUNT: &str = "paired-server";

fn read(account: &str) -> Option<String> {
    match get_generic_password(SERVICE, account) {
        Ok(bytes) => String::from_utf8(bytes).ok(),
        Err(error) => {
            log::info!("no keychain item (code {})", error.code());
            None
        }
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
    forget(account);

    set_generic_password_options(value.as_bytes(), options)
        .map_err(|error| format!("keychain write failed (code {})", error.code()))
}

fn forget(account: &str) {
    if let Err(error) = delete_generic_password(SERVICE, account) {
        log::info!("keychain delete skipped (code {})", error.code());
    }
}

pub fn read_server() -> Option<String> {
    read(SERVER_ACCOUNT)
}

pub fn save_server(origin: &str) -> Result<(), String> {
    write(SERVER_ACCOUNT, origin)
}

pub fn read_token(origin: &str) -> Option<String> {
    read(origin)
}

pub fn save_token(origin: &str, token: &str) -> Result<(), String> {
    write(origin, token)
}

pub fn forget_token(origin: &str) {
    forget(origin);
}
