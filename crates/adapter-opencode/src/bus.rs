use crate::payload::Tokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Native {
    Succeeded,
    Failed(Option<String>),
    Interrupted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusEvent {
    ExecutionStarted,
    ExecutionEnded(Native),
    StepEnded {
        message: String,
        tokens: Tokens,
    },
    Delta {
        message: String,
        kind: Kind,
        text: String,
    },
    ToolNamed {
        tool: String,
        name: String,
    },
    ToolCalled {
        tool: String,
        input: String,
    },
    ToolDone {
        tool: String,
        is_error: bool,
        output: String,
    },
    Permission {
        id: String,
        action: String,
        tool: Option<String>,
    },
    ChildCreated {
        parent: String,
    },
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub session: String,
    pub event: BusEvent,
}
