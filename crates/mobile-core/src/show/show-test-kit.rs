use markhor_contract::block::Block;
use serde_json::{Value, json};
use uuid::Uuid;

pub const SHOW: &str = "mcp__markhor__show_file";
pub const NEXT: &str = "mcp__markhor__next_step";

pub fn run(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn block(id: &str, ordinal: u64, run: Option<Uuid>, rest: Value) -> Block {
    let mut value = json!({
        "block_id": id, "ordinal": ordinal, "command_id": null, "run_id": run,
    });

    if let (Some(map), Some(extra)) = (value.as_object_mut(), rest.as_object()) {
        map.extend(extra.clone());
    }

    serde_json::from_value(value).unwrap()
}

pub fn tool(id: &str, ordinal: u64, run: u128, name: &str, output: Option<&str>) -> Block {
    block(
        id,
        ordinal,
        Some(self::run(run)),
        json!({
            "kind": "tool", "tool_id": id, "name": name, "input_preview": "{}",
            "input_blob_id": null, "is_error": false, "output_preview": output, "blob_id": null,
        }),
    )
}

pub fn failed_tool(id: &str, ordinal: u64, run: u128, name: &str, output: &str) -> Block {
    let mut made = tool(id, ordinal, run, name, Some(output));

    if let markhor_contract::block::BlockKind::Tool { is_error, .. } = &mut made.kind {
        *is_error = Some(true);
    }

    made
}

pub fn ended(ordinal: u64, run: u128, status: &str) -> Block {
    block(
        &format!("end:{ordinal}"),
        ordinal,
        Some(self::run(run)),
        json!({"kind": "run_status", "status": status, "error": null}),
    )
}

pub fn user(ordinal: u64) -> Block {
    block(
        &format!("cmd:{ordinal}"),
        ordinal,
        None,
        json!({"kind": "user_text", "text": "next", "status": "completed", "recovery": null}),
    )
}

pub fn shown(files: &str) -> String {
    format!(r#"{{"files":{files},"caption":"The result"}}"#)
}
