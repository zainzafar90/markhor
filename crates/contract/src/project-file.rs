use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, ProjectId};
use crate::project_script::ProjectScript;

/* repo root file; read only */
pub const PROJECT_FILE_NAME: &str = "markhor.json";

/* problem set: nothing is used */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectFile {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub found: bool,
    pub scripts: Vec<ProjectScript>,
    pub ignored: Vec<String>,
    pub problem: Option<String>,
}
