use serde_json::{Value, json};

const KEY_NOTE: &str = "Your own retry key, 1 to 64 characters. The same key with the same arguments replays the first result instead of doing it twice.";

pub fn none() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

pub fn list_chats() -> Value {
    none()
}

pub fn chat_id_only() -> Value {
    json!({
        "type": "object",
        "properties": { "chat_id": { "type": "string", "description": "A chat you started." } },
        "required": ["chat_id"],
        "additionalProperties": false
    })
}

pub fn read_chat() -> Value {
    json!({
        "type": "object",
        "properties": {
            "chat_id": { "type": "string", "description": "A chat you started." },
            "last_turns": { "type": "integer", "minimum": 1, "maximum": 10, "default": 1 }
        },
        "required": ["chat_id"],
        "additionalProperties": false
    })
}

pub fn create_chat() -> Value {
    json!({
        "type": "object",
        "properties": {
            "key": { "type": "string", "description": KEY_NOTE },
            "agent": { "type": "string", "enum": ["claude", "codex", "opencode", "pi", "cursor"] },
            "model": { "type": "string", "description": "From list_agents; omit for the agent's default." },
            "effort": { "type": "string", "description": "Omit for the agent's default." },
            "prompt": { "type": "string", "description": "The first message, up to 64 KiB." },
            "folder": {
                "type": "string",
                "enum": ["worktree", "same_folder"],
                "default": "worktree",
                "description": "same_folder works only while this chat and the child both ask before acting."
            }
        },
        "required": ["key", "agent", "prompt"],
        "additionalProperties": false
    })
}

pub fn send_message() -> Value {
    json!({
        "type": "object",
        "properties": {
            "key": { "type": "string", "description": KEY_NOTE },
            "chat_id": { "type": "string", "description": "A chat you started." },
            "text": { "type": "string", "description": "Up to 64 KiB." }
        },
        "required": ["key", "chat_id", "text"],
        "additionalProperties": false
    })
}

pub fn wait_for_turn() -> Value {
    json!({
        "type": "object",
        "properties": {
            "chat_id": { "type": "string", "description": "A chat you started." },
            "timeout_seconds": { "type": "integer", "minimum": 1, "maximum": 1800, "default": 600 }
        },
        "required": ["chat_id"],
        "additionalProperties": false
    })
}

pub fn schedule_task() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": { "type": "string", "enum": ["create", "delete", "run_now"], "default": "create" },
            "key": { "type": "string", "description": KEY_NOTE },
            "name": { "type": "string", "description": "1 to 80 characters." },
            "prompt": { "type": "string", "description": "What each run sends, up to 20000 characters." },
            "schedule": {
                "type": "object",
                "description": "{kind:'once', at:'YYYY-MM-DDTHH:MM'} or {kind:'at_time', time:'HH:MM', weekdays:[0..6]} or {kind:'every', minutes:15 or more}.",
                "additionalProperties": true
            },
            "time_zone": { "type": "string", "description": "An IANA zone such as Europe/London." },
            "target": {
                "type": "string",
                "enum": ["this_chat", "new_chat"],
                "default": "new_chat"
            },
            "agent": { "type": "string", "enum": ["claude", "codex", "opencode", "pi", "cursor"], "description": "For new_chat; omit for the project default." },
            "model": { "type": "string", "description": "For new_chat; from list_agents." },
            "effort": { "type": "string", "description": "For new_chat; omit for the agent's default." }
        },
        "required": ["key"],
        "additionalProperties": false
    })
}

pub fn show_file() -> Value {
    json!({
        "type": "object",
        "properties": {
            "files": {
                "type": "array",
                "items": { "type": "string" },
                "minItems": 1,
                "maxItems": 4,
                "description": "Paths inside this chat's folder."
            },
            "caption": { "type": "string", "maxLength": 200 }
        },
        "required": ["files"],
        "additionalProperties": false
    })
}

pub fn next_step() -> Value {
    json!({
        "type": "object",
        "properties": {
            "recap": { "type": "string", "maxLength": 300, "description": "What you did, in a few words." },
            "question": { "type": "string", "maxLength": 100 },
            "replies": {
                "type": "array",
                "items": { "type": "string", "maxLength": 24 },
                "maxItems": 2,
                "description": "Answers to the question; needs a question."
            }
        },
        "required": ["recap"],
        "additionalProperties": false
    })
}
