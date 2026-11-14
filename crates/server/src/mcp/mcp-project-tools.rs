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
}

impl ProjectTools {
    pub const NONE: Self = Self {
        chat: false,
        show: false,
    };
    #[cfg(test)]
    pub const CHAT: Self = Self {
        chat: true,
        show: false,
    };
    #[cfg(test)]
    pub const SHOW: Self = Self {
        chat: false,
        show: true,
    };
    #[cfg(test)]
    pub const BOTH: Self = Self {
        chat: true,
        show: true,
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

    pub fn turns_something_off(self, next: Self) -> bool {
        (self.chat && !next.chat) || (self.show && !next.show)
    }
}

pub fn read_project_tools(conn: &Connection, project: ProjectId) -> Result<ProjectTools, OpError> {
    let found: Option<(bool, bool)> = conn
        .query_row(
            "SELECT enabled, show_enabled FROM project_agent_tools WHERE project_id = ?1",
            [project.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    Ok(
        found.map_or(ProjectTools::NONE, |(chat, show)| ProjectTools {
            chat,
            show,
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

    #[test]
    fn only_on_to_off_counts_as_turning_something_off() {
        assert!(ProjectTools::BOTH.turns_something_off(ProjectTools::CHAT));
        assert!(ProjectTools::SHOW.turns_something_off(ProjectTools::NONE));
        assert!(!ProjectTools::CHAT.turns_something_off(ProjectTools::BOTH));
        assert!(!ProjectTools::CHAT.turns_something_off(ProjectTools::CHAT));
    }
}
