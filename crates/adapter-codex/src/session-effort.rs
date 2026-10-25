use serde_json::Value;

use super::{Advance, Session};
use crate::model_reset::{
    MAX_LIST_PAGES, ResetStep, config_read_line, configured_effort, listed_effort, model_list_line,
};
use crate::wire::text_at;

/* a Default effort must not keep the thread's */
#[derive(Debug, Default, PartialEq, Eq)]
pub enum EffortReset {
    #[default]
    Unneeded,
    Asking,
    Use(String),
}

impl EffortReset {
    pub fn asking(&self) -> bool {
        matches!(self, Self::Asking)
    }

    pub fn effort(&self) -> Option<&str> {
        match self {
            Self::Use(effort) => Some(effort),
            Self::Unneeded | Self::Asking => None,
        }
    }
}

impl Session {
    /* a resume model override already drops it */
    pub(super) fn keeps_effort(&self, reply: &Value) -> bool {
        self.request.resume
            && !self.fresh
            && !self.compacts()
            && self.request.model.is_some()
            && self.request.controls.effort.is_none()
            && !text_at(reply, "/reasoningEffort").is_empty()
    }

    pub(super) fn ask_default_effort(&mut self) -> Advance {
        self.effort = EffortReset::Asking;

        Advance::OpenThread(vec![config_read_line(&self.request.cwd)])
    }

    pub(super) fn effort_configured(&mut self, config: &Value) -> Advance {
        match configured_effort(config) {
            Some(effort) => self.use_effort(Some(effort)),
            None => Advance::OpenThread(vec![model_list_line(None)]),
        }
    }

    pub(super) fn effort_listed(&mut self, page: &Value) -> Advance {
        let model = self.model.clone().unwrap_or_default();

        self.pages += 1;

        match listed_effort(page, &model) {
            ResetStep::Use(effort) => self.use_effort(Some(effort)),
            ResetStep::NextPage(cursor) if self.pages < MAX_LIST_PAGES => {
                Advance::OpenThread(vec![model_list_line(Some(&cursor))])
            }
            ResetStep::NextPage(_) | ResetStep::NoDefault => {
                tracing::warn!(model, "codex lists no default effort; thread keeps its own");

                self.use_effort(None)
            }
        }
    }

    fn use_effort(&mut self, effort: Option<String>) -> Advance {
        self.effort = effort.map_or(EffortReset::Unneeded, EffortReset::Use);

        self.opening()
    }
}
