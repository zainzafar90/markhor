/* compiled ACP stub: keeps interpreter start out of S53 */
use std::io::{BufRead, Write};
use std::time::Duration;

use serde_json::{Value, json};

fn send(out: &mut impl Write, message: &Value) {
    if writeln!(out, "{message}")
        .and_then(|()| out.flush())
        .is_err()
    {
        std::process::exit(1);
    }
}

fn reply(out: &mut impl Write, id: &Value, result: Value) {
    send(
        out,
        &json!({ "jsonrpc": "2.0", "id": id, "result": result }),
    );
}

fn prompt(out: &mut impl Write, id: &Value, session: &str, hold: bool) {
    if hold {
        std::thread::sleep(Duration::from_secs(25));
    }

    let update = json!({ "sessionUpdate": "agent_message_chunk",
                         "content": { "type": "text", "text": "hello" } });

    send(
        out,
        &json!({ "jsonrpc": "2.0", "method": "session/update",
                 "params": { "sessionId": session, "update": update } }),
    );
    reply(out, id, json!({ "stopReason": "end_turn" }));
}

/* argv[1]: quick or hold */
fn main() {
    let hold = std::env::args().nth(1).as_deref() == Some("hold");
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();

    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            return;
        };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = message.get("id").cloned().unwrap_or(Value::Null);

        match message.get("method").and_then(Value::as_str) {
            Some("initialize") => reply(&mut out, &id, json!({ "protocolVersion": 1 })),
            Some("session/new") => reply(&mut out, &id, json!({ "sessionId": "stub-session" })),
            Some("session/prompt") => prompt(&mut out, &id, "stub-session", hold),
            _ => {}
        }
    }
}
