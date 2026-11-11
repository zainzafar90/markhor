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
    pub(crate) available: Option<Vec<serde_json::Value>>,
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
