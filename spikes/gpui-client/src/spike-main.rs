#[path = "api-client.rs"]
mod api_client;
#[path = "block-view.rs"]
mod block_view;
#[path = "chat-state.rs"]
mod chat_state;
#[path = "chat-stream.rs"]
mod chat_stream;
#[path = "chat-window.rs"]
mod chat_window;
#[path = "event-stream.rs"]
mod event_stream;
#[path = "markdown-model.rs"]
mod markdown_model;
#[path = "markdown-view.rs"]
mod markdown_view;
#[path = "perf-probe.rs"]
mod perf_probe;
#[path = "spike-config.rs"]
mod spike_config;
#[path = "spike-script.rs"]
mod spike_script;

use std::process::ExitCode;
use std::time::Instant;

use gpui::{App, AppContext, Bounds, KeyBinding, WindowBounds, WindowOptions, px, size};

use crate::chat_window::{ChatWindow, NextChat};
use crate::perf_probe::{Probe, ms_since, start_trace, trace};

fn main() -> ExitCode {
    let main_at = Instant::now();

    start_trace(main_at);
    let config = match spike_config::load() {
        Ok(config) => config,
        Err(message) => {
            eprintln!("markhor-gpui-spike: {message}");
            return ExitCode::FAILURE;
        }
    };

    gpui_platform::application().run(move |cx: &mut App| {
        cx.bind_keys([KeyBinding::new("ctrl-tab", NextChat, None)]);

        let bounds = Bounds::centered(None, size(px(900.), px(1000.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            ..Default::default()
        };
        let mut probe = Probe::new(main_at);
        let opening = Instant::now();
        let opened = cx.open_window(options, |window, cx| {
            probe.window_open_ms = Some(ms_since(opening));
            trace("window open");
            cx.new(|cx| ChatWindow::new(config, probe, window, cx))
        });

        match opened {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("SPIKE_ERROR cannot open window: {error:#}");
                cx.quit();
            }
        }
    });

    ExitCode::SUCCESS
}
