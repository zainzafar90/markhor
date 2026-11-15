use markhor_contract::idle_compaction::IdleCompaction;
use markhor_contract::shelf_setting::{ShelfReply, ShelveAfter};

use crate::ffi::ffi_records_shelf::ShelfRule;

/* the server's "Compact idle chats" choice */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum IdleMode {
    OnReturn,
    Never,
}

impl From<IdleCompaction> for IdleMode {
    fn from(mode: IdleCompaction) -> Self {
        match mode {
            IdleCompaction::OnReturn => Self::OnReturn,
            IdleCompaction::Never => Self::Never,
        }
    }
}

impl From<IdleMode> for IdleCompaction {
    fn from(mode: IdleMode) -> Self {
        match mode {
            IdleMode::OnReturn => Self::OnReturn,
            IdleMode::Never => Self::Never,
        }
    }
}

/* what the server holds; not configured: nobody saved yet */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ShelfServerSetting {
    pub configured: bool,
    pub rule: ShelfRule,
}

pub fn days_of(after: ShelveAfter) -> Option<u32> {
    match after {
        ShelveAfter::Day => Some(1),
        ShelveAfter::ThreeDays => Some(3),
        ShelveAfter::Week => Some(7),
        ShelveAfter::Fortnight => Some(14),
        ShelveAfter::Never => None,
    }
}

/* none: the phone offers only the five choices */
pub fn after_of(days: Option<u32>) -> Option<ShelveAfter> {
    match days {
        Some(1) => Some(ShelveAfter::Day),
        Some(3) => Some(ShelveAfter::ThreeDays),
        Some(7) => Some(ShelveAfter::Week),
        Some(14) => Some(ShelveAfter::Fortnight),
        None => Some(ShelveAfter::Never),
        Some(_) => None,
    }
}

impl From<ShelfReply> for ShelfServerSetting {
    fn from(reply: ShelfReply) -> Self {
        Self {
            configured: reply.configured,
            rule: ShelfRule {
                after_days: days_of(reply.after),
                keep_open_prs: reply.keep_open_prs,
            },
        }
    }
}
