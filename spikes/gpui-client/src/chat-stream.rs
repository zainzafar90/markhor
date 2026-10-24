use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::chat_window::ChatWindow;
use crate::event_stream::{ChatEvent, StreamItem, spawn_event_stream};

impl ChatWindow {
    pub(crate) fn start_stream(&mut self, after: u64, generation: u64, cx: &mut Context<Self>) {
        let (tx, mut rx) = mpsc::unbounded();

        spawn_event_stream(self.config.clone(), after, generation, tx);
        cx.spawn(async move |this, cx| {
            while let Some(item) = rx.next().await {
                if this
                    .update(cx, |this, cx| this.on_stream(item, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn on_stream(&mut self, item: StreamItem, cx: &mut Context<Self>) {
        let (seq, event, received) = match item {
            StreamItem::Event {
                seq,
                event,
                received,
            } => (seq, event, received),
            StreamItem::Resync(reason) => {
                eprintln!("events: resync required ({reason}); spike does not reload");
                return;
            }
        };
        let ChatEvent::Text {
            conversation_id,
            block_id,
            text,
        } = event
        else {
            return;
        };
        let index = self.chats.iter().position(|chat| {
            chat.as_ref()
                .is_some_and(|chat| chat.id == conversation_id && chat.loaded_seq < seq)
        });

        if let Some(index) = index
            && let Some(chat) = self.chats[index].as_mut()
        {
            chat.apply_text(&block_id, &text);

            if index == self.viewed {
                self.pending_paint.push(received);
                cx.notify();
            }
        }
    }
}
