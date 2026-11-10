use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

pub const MAX_THEME_LABEL_CHARS: usize = 60;

/* keep equal to THEME_ROLES in the web app */
pub const THEME_ROLE_NAMES: [&str; 42] = [
    "bg",
    "bg-sidebar",
    "bg-rail",
    "bg-raised",
    "bg-subtle",
    "bg-hover",
    "bg-active",
    "bg-user",
    "border",
    "border-strong",
    "text",
    "text-muted",
    "text-faint",
    "accent",
    "accent-text",
    "accent-tint",
    "focus",
    "selection",
    "scrollbar-thumb",
    "backdrop",
    "shadow",
    "tone-blue",
    "tone-amber",
    "tone-orange",
    "tone-red",
    "tone-green",
    "tone-gray",
    "tone-blue-bg",
    "tone-amber-bg",
    "tone-red-bg",
    "tone-green-bg",
    "code-bg",
    "code-inline-bg",
    "syntax-keyword",
    "syntax-string",
    "syntax-number",
    "syntax-comment",
    "syntax-title",
    "syntax-type",
    "syntax-attr",
    "syntax-addition-bg",
    "syntax-deletion-bg",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeScheme {
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishedThemeBody {
    pub label: String,
    pub scheme: ThemeScheme,
    pub colors: BTreeMap<String, String>,
}

/* theme null: nothing published */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedTheme {
    pub environment_id: EnvironmentId,
    pub theme: Option<PublishedThemeBody>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetPublishedTheme {
    pub theme: Option<PublishedThemeBody>,
}
