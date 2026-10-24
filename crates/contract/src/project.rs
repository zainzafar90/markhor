use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::{EnvironmentId, ProjectId};

/* read-only for agents; path is absolute */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceDir {
    pub path: String,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub project_id: ProjectId,
    pub name: String,
    pub path: String,
    pub default_harness: Harness,
    pub references: Vec<ReferenceDir>,
    pub created_at: String,
    pub last_active_at: String,
}

/* journaled whole on create and update */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectFacts {
    pub project_id: ProjectId,
    pub name: String,
    pub path: String,
    pub default_harness: Harness,
    pub references: Vec<ReferenceDir>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateProject {
    pub project_id: ProjectId,
    pub name: String,
    #[serde(default)]
    pub default_harness: Option<Harness>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenProject {
    pub project_id: ProjectId,
    pub path: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub default_harness: Option<Harness>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloneProject {
    pub project_id: ProjectId,
    pub url: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub default_harness: Option<Harness>,
}

/* None leaves a field unchanged */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProject {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub default_harness: Option<Harness>,
    #[serde(default)]
    pub references: Option<Vec<ReferenceDir>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub project: Project,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectList {
    pub environment_id: EnvironmentId,
    pub projects: Vec<Project>,
    pub next_cursor: Option<String>,
}
