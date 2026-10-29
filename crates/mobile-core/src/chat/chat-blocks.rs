use std::collections::{BTreeMap, HashMap};

use uuid::Uuid;
use zenro_contract::block::Block;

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

    /* an ordinal that moved frees its old slot; returns that slot */
    pub fn upsert(&mut self, block: Block) -> Option<u64> {
        let id = block.block_id.0.clone();
        let old = self.by_id.get(&id).map(|each| each.ordinal);

        if let Some(old) = old.filter(|old| *old != block.ordinal) {
            self.order.remove(&old);
        }

        self.order.insert(block.ordinal, id.clone());
        self.by_id.insert(id, block);

        old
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
