use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, ProjectId};

pub const ICON_EMOJI_MAX_CHARS: usize = 8;
/* larger repo images are no icon */
pub const ICON_FILE_MAX_BYTES: u64 = 256 * 1024;

/* file is a path inside the project folder */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IconChoice {
    Emoji { emoji: String },
    File { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIconChoice {
    pub project_id: ProjectId,
    pub icon: IconChoice,
}

/* only projects with a chosen icon are listed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIconChoices {
    pub environment_id: EnvironmentId,
    pub icons: Vec<ProjectIconChoice>,
}

/* null icon clears the choice */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProjectIcon {
    #[serde(default)]
    pub icon: Option<IconChoice>,
}
