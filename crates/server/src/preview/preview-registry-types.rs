use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use markhor_contract::ids::ConversationId;
use markhor_contract::preview::PreviewSlot;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::preview::listener_check::Reader;
use crate::preview::scan::Scanner;
use crate::preview::slot::{Limits, SlotShared};
use crate::preview::target::Refusal;

#[derive(Debug)]
pub enum OpenError {
    Off,
    Limit,
    Refused(Refusal),
    Gone,
    Failed(String),
}

#[derive(Debug)]
pub enum TicketError {
    Off,
    NoSuchSlot,
    TooMany,
    Failed(String),
}

pub struct Issued {
    pub gateway_port: u16,
    pub ticket: String,
}

pub struct Opened {
    pub slot: PreviewSlot,
    pub replayed: bool,
}

pub(super) struct Entry {
    pub chat: ConversationId,
    pub label: String,
    pub pid: u32,
    pub started: String,
    pub shared: Arc<SlotShared>,
    pub serve: JoinHandle<()>,
}

pub(super) struct Inner {
    pub host: Option<IpAddr>,
    pub data_dir: PathBuf,
    pub limits: Limits,
    pub scanner: Scanner,
    pub reader: Reader,
    pub table: Mutex<Vec<Option<Entry>>>,
    pub server_port: OnceLock<u16>,
    pub sweeping: AtomicBool,
}
