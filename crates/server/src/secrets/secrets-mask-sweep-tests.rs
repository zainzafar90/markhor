use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use serde_json::{Value, json};

use super::{agent_secrets, mask_clipped, mask_json_text, mask_subagent};
use crate::secrets::mask_stream::SecretMask;

const PAIRS: [[&str; 2]; 4] = [
    ["ghp_0123456789", "sk-live-zyxw"],
    ["abcdef", "abcdefghi"],
    ["päßwörd€1", "naïve-ключ"],
    ["q\"uo\\te\nx", "tab\tb\\s"],
];
const END_MARKS: [&str; 3] = ["…", "\n… [truncated]", "\n[output cut]"];
const STREAM_MARKS: [&str; 2] = ["\n… [truncated]", "\n[output cut]"];

pub(crate) struct Case {
    pub mask: SecretMask,
    pub text: String,
    pub expected: String,
    pub streamed: bool,
}

pub(crate) fn cases() -> Vec<Case> {
    let mut out = Vec::new();

    for pair in PAIRS {
        let mask = agent_secrets(&pair.map(str::to_owned));

        for form in pair
            .iter()
            .flat_map(|secret| [secret.to_string(), escaped(secret)])
        {
            for cut in form
                .char_indices()
                .skip(1)
                .map(|(at, _)| at)
                .chain([form.len()])
            {
                let head = &form[..cut];
                let case = |text: String, expected: String, streamed: bool| Case {
                    mask: mask.clone(),
                    text,
                    expected,
                    streamed,
                };

                out.extend(END_MARKS.map(|mark| {
                    let streamed = STREAM_MARKS.contains(&mark);

                    case(
                        format!("run {head}{mark}"),
                        format!("run ***{mark}"),
                        streamed,
                    )
                }));
                out.push(case(
                    format!("run {head}…\nnext"),
                    "run ***…\nnext".to_owned(),
                    false,
                ));
            }
        }
    }

    out
}

fn escaped(secret: &str) -> String {
    let quoted = Value::from(secret).to_string();

    quoted[1..quoted.len() - 1].to_owned()
}

pub(crate) fn fragment(text: &str) -> String {
    format!("{{\"command\":\"{text}")
}

fn shown_by_fields(case: &Case) -> Vec<(&'static str, String)> {
    let mut clipped = case.text.clone();
    let mut update = SubagentUpdate {
        tool_id: "t".into(),
        task_id: "k".into(),
        status: SubagentStatus::Running,
        description: case.text.clone(),
        summary: Some(case.text.clone()),
        last_tool: Some(case.text.clone()),
        tool_uses: 0,
        total_tokens: 0,
    };
    let document = mask_json_text(&case.mask, &json!({ "command": case.text }).to_string());
    let decoded = serde_json::from_str::<Value>(&document).map_or(document, |value| {
        value["command"].as_str().unwrap_or_default().to_owned()
    });

    mask_clipped(&case.mask, &mut clipped);
    mask_subagent(&case.mask, &mut update);

    vec![
        ("clipped", clipped),
        ("subagent description", update.description),
        ("subagent summary", update.summary.unwrap_or_default()),
        ("subagent last tool", update.last_tool.unwrap_or_default()),
        ("json text", mask_json_text(&case.mask, &case.text)),
        (
            "json fragment",
            mask_json_text(&case.mask, &fragment(&case.text)),
        ),
        ("json document", decoded),
    ]
}

#[test]
fn every_cut_of_every_secret_is_hidden_by_every_field_mask() {
    let mut leaks = Vec::new();

    for case in cases() {
        for (path, shown) in shown_by_fields(&case) {
            if !shown.contains(&case.expected) {
                leaks.push(format!("{path}: {:?} -> {shown:?}", case.text));
            }
        }
    }

    assert!(
        leaks.is_empty(),
        "{} leaks\n{}",
        leaks.len(),
        leaks.join("\n")
    );
}
