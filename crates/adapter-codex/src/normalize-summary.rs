/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts */
use serde_json::Value;

use super::Normalizer;
use crate::wire::text_at;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReasoningStream {
    Summary,
    Content,
}

/* one reasoning part: item, stream, index */
pub type ReasoningPart = (String, ReasoningStream, u64);

impl ReasoningStream {
    fn index_key(self) -> &'static str {
        match self {
            Self::Summary => "/summaryIndex",
            Self::Content => "/contentIndex",
        }
    }
}

impl Normalizer {
    /* parts arrive with no break between them */
    pub(super) fn reasoning_break(
        &mut self,
        params: &Value,
        stream: ReasoningStream,
    ) -> &'static str {
        let index = params.pointer(stream.index_key()).and_then(Value::as_u64);
        let part = (
            text_at(params, "/itemId").to_owned(),
            stream,
            index.unwrap_or(0),
        );
        let later = self
            .reasoning_part
            .as_ref()
            .is_some_and(|seen| *seen != part);

        self.reasoning_part = Some(part);

        if later { "\n\n" } else { "" }
    }
}
