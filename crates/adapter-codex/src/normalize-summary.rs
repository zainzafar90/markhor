use serde_json::Value;

use super::Normalizer;
use crate::wire::text_at;

impl Normalizer {
    /* summary parts arrive with no break between them */
    pub(super) fn summary_break(&mut self, params: &Value) -> &'static str {
        let item = text_at(params, "/itemId").to_owned();
        let part = params["summaryIndex"].as_u64().unwrap_or(0);

        let later = self
            .summary_part
            .as_ref()
            .is_some_and(|(seen, index)| *seen == item && part > *index);

        self.summary_part = Some((item, part));

        if later { "\n\n" } else { "" }
    }
}
