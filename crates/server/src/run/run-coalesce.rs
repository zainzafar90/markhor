use std::time::Duration;

use markhor_contract::block::{reasoning_block_id, text_block_id};
use markhor_contract::ids::{BlockId, RunId};
use tokio::time::Instant;

use crate::run::record::DeltaKind;

pub const FLUSH_INTERVAL: Duration = Duration::from_millis(50);
pub const FLUSH_BYTES: usize = 2 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub kind: DeltaKind,
    pub block_id: BlockId,
    pub text: String,
}

/* same fold the client applies to events */
pub struct BlockCursor {
    run_id: RunId,
    open: Option<(DeltaKind, BlockId)>,
    texts: u32,
    reasonings: u32,
}

impl BlockCursor {
    pub fn new(run_id: RunId) -> Self {
        Self {
            run_id,
            open: None,
            texts: 0,
            reasonings: 0,
        }
    }

    pub fn delta_block(&mut self, kind: DeltaKind) -> BlockId {
        if let Some((open_kind, block_id)) = &self.open
            && *open_kind == kind
        {
            return block_id.clone();
        }

        let block_id = match kind {
            DeltaKind::Text => {
                self.texts += 1;
                text_block_id(self.run_id, self.texts - 1)
            }
            DeltaKind::Reasoning => {
                self.reasonings += 1;
                reasoning_block_id(self.run_id, self.reasonings - 1)
            }
        };

        self.open = Some((kind, block_id.clone()));

        block_id
    }

    pub fn close(&mut self) {
        self.open = None;
    }
}

#[derive(Default)]
pub struct Coalescer {
    pending: Option<(Chunk, Instant)>,
}

impl Coalescer {
    pub fn push(
        &mut self,
        kind: DeltaKind,
        block_id: BlockId,
        text: &str,
        now: Instant,
    ) -> Vec<Chunk> {
        let mut ready = Vec::new();

        match &mut self.pending {
            Some((chunk, _)) if chunk.block_id == block_id => chunk.text.push_str(text),
            _ => {
                ready.extend(self.take());

                let chunk = Chunk {
                    kind,
                    block_id,
                    text: text.to_owned(),
                };

                self.pending = Some((chunk, now));
            }
        }

        if self
            .pending
            .as_ref()
            .is_some_and(|(chunk, _)| chunk.text.len() >= FLUSH_BYTES)
        {
            ready.extend(self.take());
        }

        ready
    }

    pub fn take(&mut self) -> Option<Chunk> {
        self.pending.take().map(|(chunk, _)| chunk)
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.pending
            .as_ref()
            .map(|(_, since)| *since + FLUSH_INTERVAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run() -> RunId {
        RunId(uuid::Uuid::nil())
    }

    #[test]
    fn tool_breaks_text_into_a_new_block() {
        let mut cursor = BlockCursor::new(run());
        let first = cursor.delta_block(DeltaKind::Text);

        assert_eq!(cursor.delta_block(DeltaKind::Text), first);

        cursor.close();

        assert_eq!(cursor.delta_block(DeltaKind::Text), text_block_id(run(), 1));
        assert_eq!(
            cursor.delta_block(DeltaKind::Reasoning),
            reasoning_block_id(run(), 0)
        );
    }

    #[test]
    fn small_deltas_merge_until_two_kib() {
        let mut coalescer = Coalescer::default();
        let now = Instant::now();
        let block = text_block_id(run(), 0);
        let mut flushed = Vec::new();

        for _ in 0..300 {
            flushed.extend(coalescer.push(DeltaKind::Text, block.clone(), "0123456789", now));
        }

        assert_eq!(flushed.len(), 1);
        assert_eq!(flushed[0].text.len(), 2050);
        assert_eq!(coalescer.deadline(), Some(now + FLUSH_INTERVAL));
        assert_eq!(
            coalescer.take().map(|chunk| chunk.text.len()),
            Some(3000 - 2050)
        );
    }

    #[test]
    fn a_new_block_flushes_the_old_one_first() {
        let mut coalescer = Coalescer::default();
        let now = Instant::now();

        coalescer.push(DeltaKind::Text, text_block_id(run(), 0), "a", now);

        let flushed = coalescer.push(DeltaKind::Reasoning, reasoning_block_id(run(), 0), "b", now);

        assert_eq!(flushed.len(), 1);
        assert_eq!(flushed[0].text, "a");
    }
}
