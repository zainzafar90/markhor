use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::harness::Harness;
use crate::ids::{AccountId, EnvironmentId, ProjectId};

/* ported from T3 Code (MIT): packages/contracts/src/project.ts */
/* absent: unchanged; null: cleared */
fn absent_or_null<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/* closed to edit tools; path is absolute */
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
    /* acp harness only; null: none stored */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_acp_agent: Option<AcpAgentId>,
    /* null: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_account_id: Option<AccountId>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_acp_agent: Option<AcpAgentId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_account_id: Option<AccountId>,
    pub references: Vec<ReferenceDir>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectCreated {
    #[serde(flatten)]
    pub facts: ProjectFacts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clone_url: Option<String>,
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
    /* absolute folder under home; none: projects root */
    #[serde(default)]
    pub parent_path: Option<String>,
}

/* None leaves a field unchanged; defaults: null clears */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProject {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub default_harness: Option<Harness>,
    #[serde(default)]
    pub references: Option<Vec<ReferenceDir>>,
    #[serde(
        default,
        deserialize_with = "absent_or_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_acp_agent: Option<Option<AcpAgentId>>,
    #[serde(
        default,
        deserialize_with = "absent_or_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_account_id: Option<Option<AccountId>>,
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
