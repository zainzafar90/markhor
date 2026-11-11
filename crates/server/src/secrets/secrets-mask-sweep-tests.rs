use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use serde_json::{Value, json};

use super::leak::leak;
use super::{agent_secrets, mask_clipped, mask_json_text, mask_subagent};
use crate::secrets::mask_stream::SecretMask;

const PAIRS: [[&str; 2]; 6] = [
    ["ghp_0123456789", "sk-live-zyxw"],
    ["abcdef", "abcdefghi"],
    ["abcdef", "defghijkl"],
    ["päßwörd€1", "naïve-ключ"],
    ["q\"uo\\te\nx", "tab\tb\\s"],
    ["alpha…\nprivateToken987", "zeta\n[output cut]tail"],
];
const END_MARKS: [&str; 3] = ["…", "\n… [truncated]", "\n[output cut]"];
const STREAM_MARKS: [&str; 2] = ["\n… [truncated]", "\n[output cut]"];

pub(crate) struct Case {
    pub mask: SecretMask,
    pub secrets: Vec<String>,
    pub text: String,
    pub expected: String,
    pub streamed: bool,
}

pub(crate) fn cases() -> Vec<Case> {
    let mut out = Vec::new();

    for pair in PAIRS {
        let secrets = pair.map(str::to_owned).to_vec();
        let mask = agent_secrets(&secrets);
        let case = |text: String, expected: String, streamed: bool| Case {
            mask: mask.clone(),
            secrets: secrets.clone(),
            text,
            expected,
            streamed,
        };

        for head in chains(&pair).iter().flat_map(|chain| heads(chain)) {
            out.extend(END_MARKS.map(|mark| {
                case(
                    format!("run {head}{mark}"),
                    format!("run ***{mark}"),
                    STREAM_MARKS.contains(&mark),
                )
            }));
            out.push(case(
                format!("run {head}…\nnext"),
                "run ***…\nnext".to_owned(),
                false,
            ));
        }
    }

    out
}

/* each form, and forms overlapping at other offsets */
fn chains(pair: &[&str; 2]) -> Vec<String> {
    let mut out = Vec::new();

    for forms in [pair.map(str::to_owned), pair.map(escaped)] {
        for (x, y) in [(&forms[0], &forms[1]), (&forms[1], &forms[0])] {
            let shared = (1..x.len().min(y.len()))
                .rev()
                .find(|&n| y.is_char_boundary(n) && x.ends_with(&y[..n]));

            out.push(x.clone());
            out.extend(shared.map(|n| format!("{x}{}", &y[n..])));
        }
    }

    out.sort_unstable();
    out.dedup();
    out
}

fn heads(form: &str) -> Vec<String> {
    let ends = form.char_indices().skip(1).map(|(at, _)| at);

    ends.chain([form.len()])
        .map(|at| form[..at].to_owned())
        .collect()
}

fn escaped(secret: &str) -> String {
    let quoted = Value::from(secret).to_string();

    quoted[1..quoted.len() - 1].to_owned()
}

pub(crate) fn fragment(text: &str) -> String {
    format!("{{\"command\":\"{text}")
}

fn shown_by_fields(case: &Case) -> Vec<(&'static str, String, String)> {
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
    let text = mask_json_text(&case.mask, &case.text);
    let in_fragment = mask_json_text(&case.mask, &fragment(&case.text));
    let want = || case.expected.clone();

    mask_clipped(&case.mask, &mut clipped);
    mask_subagent(&case.mask, &mut update);

    vec![
        ("clipped", clipped, want()),
        ("subagent description", update.description, want()),
        (
            "subagent summary",
            update.summary.unwrap_or_default(),
            want(),
        ),
        (
            "subagent last tool",
            update.last_tool.unwrap_or_default(),
            want(),
        ),
        ("json text", text, want()),
        ("json fragment", in_fragment, fragment(&case.expected)),
        ("json document", decoded, want()),
    ]
}

/* the input JSON-encodes text that holds secrets */
fn twice_escaped_cases() -> Vec<(Case, String)> {
    let mut out = Vec::new();

    for case in cases() {
        let Some(head) = case.text.strip_suffix(END_MARKS[2]) else {
            continue;
        };
        let text = format!("{}{}", fragment(&escaped(head)), END_MARKS[2]);
        let want = fragment(&case.expected);

        out.push((Case { text, ..case }, want));
    }

    out
}

#[test]
fn every_cut_of_every_secret_is_hidden_by_every_field_mask() {
    let mut leaks = Vec::new();
    let nested = twice_escaped_cases().into_iter().map(|(case, want)| {
        let shown = mask_json_text(&case.mask, &case.text);

        (
            case.text.clone(),
            vec![("twice escaped", shown, want)],
            case,
        )
    });
    let all = cases()
        .into_iter()
        .map(|case| (case.text.clone(), shown_by_fields(&case), case));

    for (text, fields, case) in all.chain(nested) {
        for (path, shown, want) in fields {
            let leaked = leak(&shown, &case.secrets, str::to_owned);

            if shown != want || leaked.is_some() {
                leaks.push(format!("{path}: {text:?} -> {shown:?} {leaked:?}"));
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
