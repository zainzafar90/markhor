use serde_json::{Value, json};

use crate::mcp::project_tools::{ProjectTools, ToolGroup};
use crate::mcp::tool_schemas::{
    chat_id_only, create_chat, list_chats, next_step, none, read_chat, schedule_task, send_message,
    show_file, wait_for_turn,
};

/* single list: advertised, dispatched, tested from here */
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub group: ToolGroup,
    pub read_only: bool,
    pub schema: fn() -> Value,
}

pub const TOOLS: [ToolSpec; 12] = [
    ToolSpec {
        name: "whoami",
        description: "Your own chat, project, agent and model in Markhor.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: none,
    },
    ToolSpec {
        name: "list_agents",
        description: "Agents and models ready to use on this machine.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: none,
    },
    ToolSpec {
        name: "list_chats",
        description: "Chats in your project: title, agent, status. At most 100.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: list_chats,
    },
    ToolSpec {
        name: "read_chat",
        description: "The final reply text of a chat you started, for its last turns. At most 64 KiB.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: read_chat,
    },
    ToolSpec {
        name: "create_chat",
        description: "Start a child chat on any ready agent with a first message. A person sees it in the sidebar and keeps every approval. Child chats cannot start chats.",
        group: ToolGroup::Chat,
        read_only: false,
        schema: create_chat,
    },
    ToolSpec {
        name: "send_message",
        description: "Queue a message in a chat you started. At most 64 KiB.",
        group: ToolGroup::Chat,
        read_only: false,
        schema: send_message,
    },
    ToolSpec {
        name: "wait_for_turn",
        description: "Wait for a chat you started to finish its turn, then return its status and final text. Returns at once when it waits on a person.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: wait_for_turn,
    },
    ToolSpec {
        name: "stop_chat",
        description: "Stop the running turn of a chat you started.",
        group: ToolGroup::Chat,
        read_only: false,
        schema: chat_id_only,
    },
    ToolSpec {
        name: "schedule_task",
        description: "Propose a scheduled task for this project. It is saved paused until a person turns it on. At most 5 a day. action delete or run_now takes only the key.",
        group: ToolGroup::Chat,
        read_only: false,
        schema: schedule_task,
    },
    ToolSpec {
        name: "list_scheduled_tasks",
        description: "The scheduled tasks of your project.",
        group: ToolGroup::Chat,
        read_only: true,
        schema: none,
    },
    ToolSpec {
        name: "show_file",
        description: "Put files from this chat's folder in the chat as cards. Use it for a screenshot or a result the person should see. Paths must be inside the folder. A self-contained .html page shown this way plays in the chat, so when a page explains better than text, write one file with inline CSS and JS.",
        group: ToolGroup::Show,
        read_only: true,
        schema: show_file,
    },
    ToolSpec {
        name: "next_step",
        description: "Call once, as the last thing before your final message. Gives the person a short recap, an optional question and up to 2 reply buttons.",
        group: ToolGroup::Show,
        read_only: true,
        schema: next_step,
    },
];

pub fn find_tool(name: &str) -> Option<&'static ToolSpec> {
    TOOLS.iter().find(|tool| tool.name == name)
}

pub fn read_only_names() -> Vec<String> {
    TOOLS
        .iter()
        .filter(|tool| tool.read_only)
        .map(|tool| tool.name.to_owned())
        .collect()
}

/* only groups the project turned on */
pub fn tools_list(on: ProjectTools) -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .filter(|tool| on.allows(tool.group))
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": (tool.schema)(),
                "annotations": {
                    "readOnlyHint": tool.read_only,
                    "destructiveHint": false,
                    "openWorldHint": false
                }
            })
        })
        .collect();

    json!({ "tools": tools })
}

#[cfg(test)]
#[path = "mcp-tool-catalog-tests.rs"]
mod tests;
