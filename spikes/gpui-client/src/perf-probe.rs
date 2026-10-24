use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;

use crate::spike_config::Script;

/* raw samples; the harness computes medians */
pub struct Probe {
    pub main_at: Instant,
    pub window_open_ms: Option<f64>,
    pub first_fetch_ms: Option<f64>,
    pub first_paint: Option<(f64, f64)>,
    pub frame_ms: Vec<f64>,
    pub switch_ms: Vec<f64>,
    pub event_paint_ms: Vec<f64>,
    pub scrolled_px: f64,
    pub blocks_loaded: usize,
    last_frame: Option<Instant>,
}

pub fn ms_since(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.
}

static PROCESS_START: OnceLock<(Instant, bool)> = OnceLock::new();

pub fn start_trace(main_at: Instant) {
    let enabled = std::env::var("SPIKE_TRACE").is_ok_and(|value| value == "1");

    PROCESS_START.get_or_init(|| (main_at, enabled));
}

/* stderr timestamps when SPIKE_TRACE=1 */
pub fn trace(label: &str) {
    if let Some((main_at, true)) = PROCESS_START.get() {
        eprintln!("trace {:>9.2} ms  {label}", ms_since(*main_at));
    }
}

pub fn unix_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs_f64() * 1000.)
        .unwrap_or(f64::NAN)
}

impl Probe {
    pub fn new(main_at: Instant) -> Self {
        Self {
            main_at,
            window_open_ms: None,
            first_fetch_ms: None,
            first_paint: None,
            frame_ms: Vec::new(),
            switch_ms: Vec::new(),
            event_paint_ms: Vec::new(),
            scrolled_px: 0.,
            blocks_loaded: 0,
            last_frame: None,
        }
    }

    pub fn record_first_paint(&mut self) {
        if self.first_paint.is_none() {
            self.first_paint = Some((ms_since(self.main_at), unix_ms()));
        }
    }

    /* returns seconds since the previous frame */
    pub fn record_frame(&mut self) -> f64 {
        let now = Instant::now();
        let dt = match self.last_frame {
            Some(previous) => (now - previous).as_secs_f64(),
            None => 0.,
        };

        if self.last_frame.is_some() {
            self.frame_ms.push(dt * 1000.);
        }

        self.last_frame = Some(now);
        dt
    }

    pub fn reset_frames(&mut self) {
        self.frame_ms.clear();
        self.last_frame = None;
    }

    pub fn emit(&self, script: Script) {
        let (paint_since_main_ms, paint_unix_ms) = self.first_paint.unwrap_or((f64::NAN, f64::NAN));
        let result = json!({
            "script": format!("{script:?}").to_lowercase(),
            "window_open_ms": self.window_open_ms,
            "first_fetch_ms": self.first_fetch_ms,
            "first_paint_since_main_ms": paint_since_main_ms,
            "first_paint_unix_ms": paint_unix_ms,
            "frame_ms": self.frame_ms,
            "switch_ms": self.switch_ms,
            "event_paint_ms": self.event_paint_ms,
            "scrolled_px": self.scrolled_px,
            "blocks_loaded": self.blocks_loaded,
        });

        println!("SPIKE_RESULT {result}");
    }
}
