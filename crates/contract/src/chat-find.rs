use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* matches in one chat, oldest first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFindResults {
    pub environment_id: EnvironmentId,
    pub query: String,
    /* first ordinal, then gaps; keeps the reply small */
    pub steps: Vec<u64>,
    /* counts[i] matches sit in the i-th block */
    pub counts: Vec<u32>,
    /* newer blocks are counted by the client */
    pub newest_ordinal: u64,
    /* true: only the newest blocks are listed */
    pub truncated: bool,
}

/* ascending ordinals to first-then-gaps */
pub fn ordinal_steps(ordinals: &[u64]) -> Vec<u64> {
    let mut previous = 0;

    ordinals
        .iter()
        .map(|&ordinal| {
            let step = ordinal - previous;

            previous = ordinal;
            step
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_the_first_ordinal_then_gaps() {
        assert_eq!(ordinal_steps(&[12, 40, 42]), [12, 28, 2]);
        assert!(ordinal_steps(&[]).is_empty());
    }
}
