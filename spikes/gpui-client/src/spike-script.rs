use std::io::Write;
use std::time::Instant;

use gpui::{Context, Window, px};

use crate::chat_window::ChatWindow;
use crate::perf_probe::{ms_since, trace};
use crate::spike_config::Script;

const WARMUP_SWITCHES: usize = 10;
const MEASURED_SWITCHES: usize = 100;
const SCROLL_PX_PER_SECOND: f64 = 22_000.;
const MAX_STEP_SECONDS: f64 = 0.05;
const SCROLL_PRELOAD_BLOCKS: usize = 2_100;

impl ChatWindow {
    fn script_running(&self) -> bool {
        self.config.script != Script::Interactive && !self.script_done
    }

    fn both_loaded(&self) -> bool {
        self.chats.iter().all(Option::is_some)
    }

    /* paint notes resolve on the following frame tick */
    pub(crate) fn after_render(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_content = self.chats[self.viewed]
            .as_ref()
            .is_some_and(|chat| !chat.blocks.is_empty());

        self.painted_content |= has_content;
        self.painting.append(&mut self.pending_paint);

        if let Some(started) = self.pending_switch.take() {
            self.painting_switch = Some(started);
        }

        let first_paint_due = has_content && self.probe.first_paint.is_none();
        let notes_due = !self.painting.is_empty() || self.painting_switch.is_some();

        if first_paint_due || notes_due || self.script_running() {
            let view = cx.entity().downgrade();

            window.on_next_frame(move |window, cx| {
                if view
                    .update(cx, |this, cx| this.on_frame(window, cx))
                    .is_err()
                {
                    eprintln!("frame callback after the window closed");
                }
            });
        }
    }

    fn on_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dt = self.probe.record_frame();

        if self.painted_content && self.probe.first_paint.is_none() {
            trace("first paint");
            self.probe.record_first_paint();
        }

        for received in self.painting.drain(..) {
            self.probe.event_paint_ms.push(ms_since(received));
        }

        if let Some(started) = self.painting_switch.take() {
            self.probe.switch_ms.push(ms_since(started));
        }

        if self.script_running() {
            self.step_script(dt, window, cx);
        }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.script_done = true;
        self.probe.blocks_loaded = self
            .chats
            .iter()
            .flatten()
            .map(|chat| chat.blocks.len())
            .sum();
        self.probe.emit(self.config.script);
        cx.quit();
    }

    fn step_script(&mut self, dt: f64, window: &mut Window, cx: &mut Context<Self>) {
        match self.config.script {
            Script::Interactive => {}
            Script::Cold => {
                if self.probe.first_paint.is_some() {
                    self.finish(cx);
                }
            }
            Script::Switch => self.step_switch(cx),
            Script::Scroll => self.step_scroll(dt, cx),
            Script::Stream => self.step_stream(window, cx),
        }

        cx.notify();
    }

    fn step_switch(&mut self, cx: &mut Context<Self>) {
        if !self.both_loaded() || self.probe.first_paint.is_none() {
            self.probe.reset_frames();
            return;
        }

        if self.probe.switch_ms.len() >= WARMUP_SWITCHES + MEASURED_SWITCHES {
            self.finish(cx);
            return;
        }

        if self.painting_switch.is_none() && self.pending_switch.is_none() {
            self.switch_to(1 - self.viewed, cx);
        }
    }

    fn step_scroll(&mut self, dt: f64, cx: &mut Context<Self>) {
        let viewed = self.viewed;
        let Some(chat) = self.chats[viewed].as_mut() else {
            return;
        };
        let wants_older = chat.blocks.len() < SCROLL_PRELOAD_BLOCKS && chat.next_before.is_some();

        if wants_older || self.probe.first_paint.is_none() {
            let before = chat
                .next_before
                .filter(|_| wants_older && !chat.loading_older);

            if before.is_some() {
                chat.loading_older = true;
            }

            self.probe.reset_frames();

            if before.is_some() {
                self.load_page(viewed, before, cx);
            }

            return;
        }

        let top = chat.list.logical_scroll_top();
        let at_top = top.item_ix == 0 && top.offset_in_item <= px(0.);
        let distance = SCROLL_PX_PER_SECOND * dt.min(MAX_STEP_SECONDS);

        chat.list.scroll_by(px(-distance as f32));

        let started = *self.script_started.get_or_insert_with(Instant::now);

        if at_top || started.elapsed().as_secs() >= self.config.run_seconds {
            self.finish(cx);
            return;
        }

        self.probe.scrolled_px += distance;
    }

    fn step_stream(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.both_loaded() || self.probe.first_paint.is_none() {
            self.probe.reset_frames();
            return;
        }

        let started = *self.script_started.get_or_insert_with(|| {
            println!("SPIKE_READY");

            if let Err(error) = std::io::stdout().flush() {
                eprintln!("cannot flush SPIKE_READY: {error}");
            }

            Instant::now()
        });

        if started.elapsed().as_secs() >= self.config.run_seconds {
            self.finish(cx);
        }
    }
}
