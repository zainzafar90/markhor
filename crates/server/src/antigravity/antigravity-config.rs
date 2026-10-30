use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use markhor_adapter_acp::Timeouts;

use crate::antigravity::error::Limits;
use crate::antigravity::pin::{Pin, Unsupported, current_pin, launch_args};
use crate::antigravity::spec::HOME_VAR;

pub struct Config {
    pub data_dir: PathBuf,
    pub pin: Result<Pin, Unsupported>,
    pub args: Vec<String>,
    pub limits: Limits,
    pub timeouts: Timeouts,
    /* how long sign-in waits for the person in the browser */
    pub sign_in_wait: Duration,
    pub home: Option<OsString>,
    pub is_loaded: Box<dyn Fn() -> bool + Send + Sync>,
}

impl Config {
    pub fn production(data_dir: PathBuf, is_loaded: Box<dyn Fn() -> bool + Send + Sync>) -> Self {
        Self {
            data_dir,
            pin: current_pin(),
            args: launch_args(std::env::consts::OS),
            limits: Limits::default(),
            timeouts: Timeouts::default(),
            sign_in_wait: Duration::from_secs(330),
            home: std::env::var_os(HOME_VAR),
            is_loaded,
        }
    }
}
