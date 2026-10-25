use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use reqwest::Client;
use serde::Serialize;

use crate::server::choice::{Candidate, Tried};
use crate::tracker::counts::Counts;
use crate::tracker::run::Tracker;
use crate::tray::state::{Link, TrayState};

/* what the local page shows */
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum Phase {
    Searching,
    Connected,
    NoServer {
        tried: Vec<Tried>,
        can_start: bool,
        launchd_installed: bool,
        bind: String,
    },
    Starting,
    Failed {
        message: String,
    },
}

pub struct Inner {
    pub phase: Phase,
    pub server: Option<Candidate>,
    /* only this pid may ever get SIGTERM */
    pub own_pid: Option<u32>,
    pub own_failures: u32,
    pub tray: TrayState,
    pub pending_chat: Option<String>,
    pub windows_opened: u32,
    pub zoom: f64,
    pub quitting: bool,
    pub keychain_tokens: bool,
    pub allowed_origins: Vec<String>,
}

pub struct Shell {
    pub settings_path: PathBuf,
    pub client: Client,
    pub tracker: Tracker,
    inner: Mutex<Inner>,
}

impl Shell {
    pub fn new(settings_path: PathBuf, client: Client, tracker: Tracker) -> Self {
        let inner = Inner {
            phase: Phase::Searching,
            server: None,
            own_pid: None,
            own_failures: 0,
            tray: TrayState {
                link: Link::Searching,
                server: None,
                counts: None,
            },
            pending_chat: None,
            windows_opened: 0,
            zoom: 1.0,
            quitting: false,
            keychain_tokens: false,
            allowed_origins: Vec::new(),
        };

        Self {
            settings_path,
            client,
            tracker,
            inner: Mutex::new(inner),
        }
    }

    /* a poisoned lock still holds usable state */
    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn server_origin(&self) -> Option<String> {
        self.lock()
            .server
            .as_ref()
            .map(|server| server.origin.clone())
    }

    pub fn running_runs(&self) -> Option<usize> {
        let inner = self.lock();

        match (&inner.tray.link, &inner.tray.counts) {
            (Link::Live, Some(Counts { running, .. })) => Some(*running),
            _ => None,
        }
    }
}
