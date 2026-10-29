use zenro_contract::unix_time::unix_millis;
use zenro_contract::usage_limits::LimitWindow;

use crate::ffi::ffi_records_usage::LimitLevel;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResetState {
    Ahead(String),
    Passed,
    Unknown,
}

pub fn limit_level(fraction: Option<f64>) -> LimitLevel {
    match fraction {
        Some(value) if value >= 0.9 => LimitLevel::Critical,
        Some(value) if value >= 0.75 => LimitLevel::Warning,
        _ => LimitLevel::Ok,
    }
}

/* the two largest units */
pub fn duration_text(ms: i64) -> String {
    if ms < MINUTE {
        return "<1m".to_owned();
    }

    if ms < HOUR {
        return format!("{}m", ms / MINUTE);
    }

    if ms < DAY {
        return format!("{}h {}m", ms / HOUR, ms % HOUR / MINUTE);
    }

    format!("{}d {}h", ms / DAY, ms % DAY / HOUR)
}

pub fn reset_state(iso: Option<&str>, now: i64) -> ResetState {
    let Some(at) = iso.and_then(unix_millis) else {
        return ResetState::Unknown;
    };

    if at <= now {
        return ResetState::Passed;
    }

    ResetState::Ahead(duration_text(at - now))
}

/* "2h 12m", "reset" once passed, "—" when unknown */
pub fn reset_short(reset: &ResetState) -> String {
    match reset {
        ResetState::Ahead(text) => text.clone(),
        ResetState::Passed => "reset".to_owned(),
        ResetState::Unknown => "—".to_owned(),
    }
}

pub struct WindowView {
    pub id: String,
    pub label: String,
    pub percent: Option<u32>,
    pub level: LimitLevel,
    pub reset: ResetState,
}

pub fn window_view(window: &LimitWindow, now: i64) -> WindowView {
    let reset = reset_state(window.resets_at.as_deref(), now);
    /* a passed reset makes an old reading harmless */
    let level = if reset == ResetState::Passed {
        LimitLevel::Ok
    } else {
        limit_level(window.used_fraction)
    };

    WindowView {
        id: window.id.clone(),
        label: window.label.clone(),
        percent: window
            .used_fraction
            .map(|fraction| (fraction * 100.0).round() as u32),
        level,
        reset,
    }
}

#[cfg(test)]
#[path = "usage-limit-tests.rs"]
mod tests;
