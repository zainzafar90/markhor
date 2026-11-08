use std::collections::{BTreeMap, HashMap};

use markhor_contract::block::{Block, BlockKind};
use uuid::Uuid;

#[derive(Default)]
pub struct BlockIndex {
    by_id: HashMap<String, Block>,
    order: BTreeMap<u64, String>,
}

impl BlockIndex {
    pub fn get(&self, id: &str) -> Option<&Block> {
        self.by_id.get(id)
    }

    pub fn next_ordinal(&self) -> u64 {
        self.order.keys().next_back().map_or(1, |last| last + 1)
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /* moved ordinal frees and returns its old slot */
    pub fn upsert(&mut self, block: Block) -> Option<u64> {
        let old = self.by_id.get(&block.block_id.0).map(|each| each.ordinal);

        self.upsert_batch(vec![block]);

        old
    }

    /* free old slots first so swaps keep both */
    pub fn upsert_batch(&mut self, blocks: Vec<Block>) -> Option<u64> {
        let mut low: Option<u64> = None;

        for block in &blocks {
            let old = self.by_id.get(&block.block_id.0).map(|each| each.ordinal);

            low = Some(
                low.unwrap_or(u64::MAX)
                    .min(block.ordinal)
                    .min(old.unwrap_or(u64::MAX)),
            );

            if let Some(old) = old.filter(|old| *old != block.ordinal)
                && self.order.get(&old) == Some(&block.block_id.0)
            {
                self.order.remove(&old);
            }
        }

        for block in blocks {
            let id = block.block_id.0.clone();

            self.order.insert(block.ordinal, id.clone());
            self.by_id.insert(id, block);
        }

        low
    }

    /* grows a streaming text block in place; None when it is not one */
    pub fn append_text(&mut self, id: &str, delta: &str, reasoning: bool) -> Option<u64> {
        let block = self.by_id.get_mut(id)?;

        match &mut block.kind {
            BlockKind::AssistantText { text } if !reasoning => text.push_str(delta),
            BlockKind::Reasoning { text } if reasoning => text.push_str(delta),
            _ => return None,
        }

        Some(block.ordinal)
    }

    pub fn clear(&mut self) {
        self.by_id.clear();
        self.order.clear();
    }

    pub fn ordered(&self) -> impl Iterator<Item = &Block> {
        self.order.values().filter_map(|id| self.by_id.get(id))
    }

    pub fn ordered_from(&self, ordinal: u64) -> impl Iterator<Item = &Block> {
        self.order
            .range(ordinal..)
            .filter_map(|(_, id)| self.by_id.get(id))
    }

    pub fn before(&self, ordinal: u64) -> Option<&Block> {
        let (_, id) = self.order.range(..ordinal).next_back()?;

        self.by_id.get(id)
    }

    pub fn last(&self) -> Option<&Block> {
        let (_, id) = self.order.iter().next_back()?;

        self.by_id.get(id)
    }

    pub fn first_ordinal(&self) -> Option<u64> {
        self.order.keys().next().copied()
    }

    pub fn rewound_by(&self, rewind: Uuid) -> Vec<Block> {
        self.ordered()
            .filter(|block| block.rewound == Some(rewind))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
#[path = "chat-blocks-tests.rs"]
mod tests;
