use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use reqwest::Client;
use serde::Serialize;

use crate::server::choice::{Candidate, Tried};
use crate::shell::fence::Fence;
use crate::sync::poison_lock::lock;
use crate::tracker::counts::Counts;
use crate::tracker::run::Tracker;
use crate::tray::state::{Link, TrayState};
use crate::window::chat_delivery::Loading;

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
    AddServer,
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
    pub pending_prompt: Option<String>,
    pub loading: Loading,
    pub windows_opened: u32,
    pub zoom: f64,
    pub quitting: bool,
    pub last_quit_press: Option<std::time::Instant>,
    pub keychain_tokens: bool,
    pub allowed_origins: Vec<String>,
    /* reload after paired window gets token */
    pub pair_followers: Vec<String>,
}

pub struct Shell {
    pub settings_path: PathBuf,
    pub client: Client,
    pub tracker: Tracker,
    pub fence: Fence,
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
                update: None,
            },
            pending_chat: None,
            pending_prompt: None,
            loading: Loading::default(),
            windows_opened: 0,
            zoom: 1.0,
            quitting: false,
            last_quit_press: None,
            keychain_tokens: false,
            allowed_origins: Vec::new(),
            pair_followers: Vec::new(),
        };

        Self {
            settings_path,
            client,
            tracker,
            fence: Fence::default(),
            inner: Mutex::new(inner),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    pub fn server_origin(&self) -> Option<String> {
        self.lock()
            .server
            .as_ref()
            .map(|server| server.origin.clone())
    }

    /* (running, waiting on you); None when not live */
    pub fn busy_chats(&self) -> Option<(usize, usize)> {
        let inner = self.lock();

        match (&inner.tray.link, &inner.tray.counts) {
            (Link::Live, Some(Counts { running, waiting })) => Some((*running, waiting.len())),
            _ => None,
        }
    }
}
