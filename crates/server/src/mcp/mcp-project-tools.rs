use markhor_contract::ids::ProjectId;
use rusqlite::{Connection, OptionalExtension};

use crate::op_error::OpError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolGroup {
    Chat,
    Show,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectTools {
    pub chat: bool,
    pub show: bool,
    /* the CLI also loads the user's own servers */
    pub own_mcp: bool,
}

impl ProjectTools {
    /* a project with no saved row */
    pub const DEFAULT: Self = Self {
        chat: false,
        show: true,
        own_mcp: false,
    };
    #[cfg(test)]
    pub const NONE: Self = Self {
        chat: false,
        show: false,
        own_mcp: false,
    };
    #[cfg(test)]
    pub const CHAT: Self = Self {
        chat: true,
        show: false,
        own_mcp: false,
    };
    #[cfg(test)]
    pub const SHOW: Self = Self {
        chat: false,
        show: true,
        own_mcp: false,
    };
    #[cfg(test)]
    pub const BOTH: Self = Self {
        chat: true,
        show: true,
        own_mcp: false,
    };
    #[cfg(test)]
    pub const OWN: Self = Self {
        chat: true,
        show: true,
        own_mcp: true,
    };

    pub fn allows(self, group: ToolGroup) -> bool {
        match group {
            ToolGroup::Chat => self.chat,
            ToolGroup::Show => self.show,
        }
    }

    pub fn any(self) -> bool {
        self.chat || self.show
    }
}

pub fn read_project_tools(conn: &Connection, project: ProjectId) -> Result<ProjectTools, OpError> {
    let found: Option<(bool, bool, bool)> = conn
        .query_row(
            "SELECT enabled, show_enabled, own_mcp_enabled FROM project_agent_tools WHERE project_id = ?1",
            [project.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    Ok(
        found.map_or(ProjectTools::DEFAULT, |(chat, show, own_mcp)| {
            ProjectTools {
                chat,
                show,
                own_mcp,
            }
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_switch_offers_only_its_own_group() {
        assert!(ProjectTools::CHAT.allows(ToolGroup::Chat));
        assert!(!ProjectTools::CHAT.allows(ToolGroup::Show));
        assert!(ProjectTools::SHOW.allows(ToolGroup::Show));
        assert!(!ProjectTools::SHOW.allows(ToolGroup::Chat));
        assert!(ProjectTools::BOTH.any());
        assert!(!ProjectTools::NONE.any());
    }
}
