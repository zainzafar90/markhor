use std::ffi::OsString;
use std::path::PathBuf;

use crate::terminal::shell::{Fallback, pick_shell};

/* read once at start; no request can change any of it */
#[derive(Clone)]
pub struct TerminalConfig {
    pub shell: PathBuf,
    pub env: Vec<(OsString, OsString)>,
    /* terminals are refused when the server allows a public bind */
    pub public_bind: bool,
}

impl TerminalConfig {
    pub fn from_process(public_bind: bool) -> Self {
        let user_shell = std::env::var_os("SHELL");

        Self {
            shell: pick_shell(user_shell.as_deref(), Fallback::here(), |path| {
                path.is_file()
            }),
            env: std::env::vars_os().collect(),
            public_bind,
        }
    }
}
