use std::time::Instant;

use gpui::{
    AnyElement, AppContext, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Window, actions, div, list, px, rgb,
};
use ureq::Agent;

use crate::api_client::{ApiError, fetch_page, request_agent};
use crate::block_view::render_block;
use crate::chat_state::{ChatState, LoadedPage, prepare_page};
use crate::perf_probe::{Probe, ms_since, trace};
use crate::spike_config::{Config, Script};

actions!(spike, [NextChat]);

pub struct ChatWindow {
    pub(crate) config: Config,
    pub(crate) chats: [Option<ChatState>; 2],
    pub(crate) viewed: usize,
    pub(crate) probe: Probe,
    pub(crate) pending_paint: Vec<Instant>,
    pub(crate) painting: Vec<Instant>,
    pub(crate) pending_switch: Option<Instant>,
    pub(crate) painting_switch: Option<Instant>,
    pub(crate) painted_content: bool,
    pub(crate) script_done: bool,
    pub(crate) script_started: Option<Instant>,
    agent: Agent,
    focus: FocusHandle,
    stream_started: bool,
}

impl ChatWindow {
    pub fn new(config: Config, probe: Probe, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let viewed = usize::from(config.script == Script::Stream);

        window.focus(&focus, cx);

        let mut this = Self {
            config,
            chats: [None, None],
            viewed,
            probe,
            pending_paint: Vec::new(),
            painting: Vec::new(),
            pending_switch: None,
            painting_switch: None,
            painted_content: false,
            script_done: false,
            script_started: None,
            agent: request_agent(),
            focus,
            stream_started: false,
        };

        this.load_page(viewed, None, cx);
        this.load_page(1 - viewed, None, cx);
        this
    }

    pub(crate) fn load_page(&mut self, index: usize, before: Option<u64>, cx: &mut Context<Self>) {
        let agent = self.agent.clone();
        let config = self.config.clone();
        let chat = config.chats[index].clone();

        cx.spawn(async move |this, cx| {
            let page = cx
                .background_spawn(async move {
                    let started = Instant::now();
                    let page = fetch_page(&agent, &config, &chat, before);
                    let fetch_ms = ms_since(started);

                    trace(&format!(
                        "page fetched for chat {index} in {fetch_ms:.1} ms"
                    ));
                    (page.map(prepare_page), fetch_ms)
                })
                .await;
            let applied = this.update(cx, |this, cx| this.on_page(index, before, page, cx));

            if applied.is_err() {
                eprintln!("page for chat {index} arrived after the window closed");
            }
        })
        .detach();
    }

    fn on_page(
        &mut self,
        index: usize,
        before: Option<u64>,
        (page, fetch_ms): (Result<LoadedPage, ApiError>, f64),
        cx: &mut Context<Self>,
    ) {
        if before.is_none() && index == self.viewed {
            self.probe.first_fetch_ms = Some(fetch_ms);
        }

        let page = match page {
            Ok(page) => page,
            Err(error) => {
                eprintln!(
                    "SPIKE_ERROR loading chat {}: {error}",
                    self.config.chats[index]
                );
                if self.config.script != Script::Interactive {
                    cx.quit();
                }
                return;
            }
        };

        if !self.stream_started {
            self.stream_started = true;
            self.start_stream(page.seq, page.journal_generation, cx);
        }

        match (before.is_some(), self.chats[index].as_mut()) {
            (true, Some(chat)) => chat.prepend_page(page),
            _ => {
                let id = self.config.chats[index].clone();

                self.chats[index] = Some(ChatState::from_page(id, page));
            }
        }

        trace(&format!("page applied for chat {index}"));

        cx.notify();
    }

    pub(crate) fn switch_to(&mut self, index: usize, cx: &mut Context<Self>) {
        self.viewed = index;
        self.pending_switch = Some(Instant::now());
        cx.notify();
    }

    fn render_item(&self, index: usize) -> AnyElement {
        let block = self.chats[self.viewed]
            .as_ref()
            .and_then(|chat| chat.blocks.get(index));

        match block {
            Some(block) => render_block(block),
            None => div().into_any_element(),
        }
    }
}

impl Render for ChatWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.chats[self.viewed] {
            Some(chat) => {
                let render_item =
                    cx.processor(|this: &mut Self, index: usize, _, _| this.render_item(index));

                list(chat.list.clone(), render_item)
                    .size_full()
                    .into_any_element()
            }
            None => div().p_6().child("loading…").into_any_element(),
        };
        let count = self.chats[self.viewed]
            .as_ref()
            .map_or(0, |chat| chat.blocks.len());
        let header = format!(
            "chat {} of 2 · {count} blocks · ctrl-tab switches",
            self.viewed + 1
        );

        self.after_render(window, cx);
        trace("render");

        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &NextChat, _, cx| this.switch_to(1 - this.viewed, cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x16171b))
            .text_color(rgb(0xe3e5e8))
            .text_size(px(14.))
            .child(
                div()
                    .px_6()
                    .py_2()
                    .text_size(px(12.))
                    .text_color(rgb(0x8a909c))
                    .child(header),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
