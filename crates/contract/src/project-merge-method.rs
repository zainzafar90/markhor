use serde::{Deserialize, Serialize};

use crate::git_action::MergeMethod;
use crate::ids::{EnvironmentId, ProjectId};

/* null: remembered method, else repo default */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMergeMethod {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub method: Option<MergeMethod>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProjectMergeMethod {
    pub method: Option<MergeMethod>,
}
