use std::collections::HashMap;

use serde::Deserialize;
use serde::de::IgnoredAny;

/* settings hold secrets: read model and thinking only */
#[derive(Deserialize)]
pub(crate) struct ModelOnly {
    pub(crate) model: Option<String>,
    #[serde(rename = "alwaysThinkingEnabled")]
    pub(crate) thinking: Option<bool>,
    pub(crate) env: Option<EnvModel>,
    #[serde(rename = "availableModels")]
    pub(crate) available: Option<serde_json::Value>,
    #[serde(rename = "managedSourcesBehavior")]
    pub(crate) behavior: Option<String>,
    /* key names only; values are dropped */
    #[serde(flatten)]
    pub(crate) others: HashMap<String, Option<IgnoredAny>>,
}

#[derive(Deserialize)]
pub(crate) struct EnvModel {
    #[serde(rename = "ANTHROPIC_MODEL")]
    pub(crate) model: Option<String>,
}

impl ModelOnly {
    /* a non-array list reads as empty */
    pub(crate) fn allowed(&self) -> Option<Vec<String>> {
        let list = self.available.as_ref().filter(|value| !value.is_null())?;

        Some(
            list.as_array()
                .into_iter()
                .flatten()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect(),
        )
    }
}
