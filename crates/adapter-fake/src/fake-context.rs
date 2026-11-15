use markhor_contract::adapter::AdapterEvent;
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::context_window::{CompactTrigger, Compaction, ContextFill};
use markhor_contract::run_end::RunNotice;

use markhor_contract::mcp_server_state::{McpConnection, McpServerState};

use crate::fake_script::{Script, Step};

pub const FAKE_WINDOW: u64 = 200_000;
pub const FAKE_AFTER_COMPACT: u64 = 3_000;

impl Script {
    pub fn context(self, used_tokens: u64, window_tokens: Option<u64>) -> Self {
        self.step(Step::Emit(AdapterEvent::Context(ContextFill {
            used_tokens,
            window_tokens,
        })))
    }

    pub fn model_changed(self, model: &str) -> Self {
        self.step(Step::Emit(AdapterEvent::ModelChanged(model.to_owned())))
    }

    pub fn commands(self, commands: Vec<AgentCommand>) -> Self {
        self.step(Step::Emit(AdapterEvent::Commands(commands)))
    }

    pub fn mcp_server(self, name: &str, state: McpConnection) -> Self {
        self.step(Step::Emit(AdapterEvent::McpServer(McpServerState {
            name: name.to_owned(),
            state,
        })))
    }

    pub fn mcp_snapshot(self, servers: Vec<McpServerState>) -> Self {
        self.step(Step::Emit(AdapterEvent::McpSnapshot(servers)))
    }

    pub fn compacting(self, trigger: CompactTrigger) -> Self {
        self.step(Step::Emit(AdapterEvent::Compacting(trigger)))
    }

    pub fn compacted(self, before_tokens: Option<u64>, after_tokens: Option<u64>) -> Self {
        self.step(Step::Emit(AdapterEvent::Compacted(Compaction {
            before_tokens,
            after_tokens,
        })))
    }
}

pub const COMPACT_FAILS_DIRECTIVE: &str = "[fake:compact-fails]";

/* the idle compaction before a send; it may fail and send anyway */
pub fn compact_first(started: Script, text: &str) -> Script {
    let started = started.compacting(CompactTrigger::Idle);

    if text.contains(COMPACT_FAILS_DIRECTIVE) {
        return started.step(Step::Emit(AdapterEvent::Notice(
            RunNotice::compaction_failed("Could not compact; sent as is"),
        )));
    }

    started.compacted(None, Some(FAKE_AFTER_COMPACT))
}

/* like Codex: no before count; server fills it */
pub fn compact_script(started: Script) -> Script {
    started
        .compacting(CompactTrigger::Manual)
        .compacted(None, Some(FAKE_AFTER_COMPACT))
        .completed()
}

/* grows with the prompt, so runs differ */
pub fn echo_fill(text: &str) -> u64 {
    10_000 + 100 * text.len() as u64
}
