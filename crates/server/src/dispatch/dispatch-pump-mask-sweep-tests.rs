use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use markhor_contract::ids::CommandId;
use markhor_contract::question::{AgentQuestion, QuestionOption};
use markhor_contract::run_end::{NoticeKind, RunNotice};
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};

use super::AgentMask;
use crate::secrets::mask_clip_stream::ClipStream;
use crate::secrets::mask_fields::leak::leak;
use crate::secrets::mask_fields::sweep::{Case, cases, fragment};

fn whole_events(text: &str) -> Vec<(AdapterEvent, usize)> {
    let owned = || text.to_owned();
    let question = AgentQuestion {
        id: "q".into(),
        header: owned(),
        question: owned(),
        options: vec![QuestionOption {
            label: owned(),
            description: owned(),
        }],
        multi_select: false,
        allow_other: false,
    };
    let update = SubagentUpdate {
        tool_id: "t".into(),
        task_id: "k".into(),
        status: SubagentStatus::Running,
        description: owned(),
        summary: Some(owned()),
        last_tool: Some(owned()),
        tool_uses: 0,
        total_tokens: 0,
    };

    vec![
        (
            AdapterEvent::ToolCall {
                tool_id: "t".into(),
                name: owned(),
                input: fragment(text),
            },
            2,
        ),
        (
            AdapterEvent::ToolUpdate {
                tool_id: "t".into(),
                name: owned(),
                input: owned(),
            },
            2,
        ),
        (
            AdapterEvent::ToolResult {
                tool_id: "t".into(),
                is_error: false,
                output: owned(),
            },
            1,
        ),
        (
            AdapterEvent::ApprovalRequested {
                native_id: "n".into(),
                tool_name: owned(),
                summary: owned(),
                can_allow_session: false,
                origin: Some(owned()),
            },
            3,
        ),
        (
            AdapterEvent::QuestionAsked {
                native_id: "n".into(),
                questions: vec![question],
            },
            4,
        ),
        (
            AdapterEvent::SteerRefused {
                command_id: CommandId::new_v7(),
                reason: owned(),
            },
            1,
        ),
        (
            AdapterEvent::SteerUnknown {
                command_id: CommandId::new_v7(),
                reason: owned(),
            },
            1,
        ),
        (
            AdapterEvent::Commands(vec![AgentCommand {
                name: "c".into(),
                description: Some(owned()),
                kind: AgentCommandKind::Command,
            }]),
            1,
        ),
        (AdapterEvent::Subagent(update), 3),
        (
            AdapterEvent::Notice(RunNotice {
                kind: NoticeKind::Stalled,
                text: owned(),
            }),
            1,
        ),
        (
            AdapterEvent::Ended {
                status: TurnEndStatus::Failed,
                error: Some(owned()),
            },
            1,
        ),
    ]
}

fn streamed(case: &Case, split: usize) -> Vec<(&'static str, String)> {
    let (head, tail) = case.text.split_at(split);
    let tool = |delta| AdapterEvent::ToolOutput {
        tool_id: "t".into(),
        delta,
        replace: false,
    };
    let wraps: [(&str, fn(String) -> AdapterEvent); 3] = [
        ("text", AdapterEvent::TextDelta),
        ("reasoning", AdapterEvent::ReasoningDelta),
        ("tool output", tool),
    ];

    wraps
        .into_iter()
        .map(|(path, wrap)| {
            let mut mask = AgentMask::new(case.mask.clone());
            let mut out = mask.event(wrap(head.to_owned()));

            out.extend(mask.event(wrap(tail.to_owned())));
            out.extend(mask.drain());

            let held: String = mask.tools.values_mut().map(ClipStream::finish).collect();

            (path, out.iter().map(delta_text).collect::<String>() + &held)
        })
        .collect()
}

fn delta_text(event: &AdapterEvent) -> &str {
    match event {
        AdapterEvent::TextDelta(text) | AdapterEvent::ReasoningDelta(text) => text,
        AdapterEvent::ToolOutput { delta, .. } => delta,
        _ => "",
    }
}

fn debug_inner(text: &str) -> String {
    let quoted = format!("{text:?}");

    quoted[1..quoted.len() - 1].to_owned()
}

fn splits(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.char_indices().map(|(at, _)| at).chain([text.len()])
}

#[test]
fn every_cut_of_every_secret_is_hidden_by_every_event_field() {
    let mut leaks = Vec::new();

    for case in cases() {
        let expected = debug_inner(&case.expected);

        for (event, fields) in whole_events(&case.text) {
            let shown = format!("{:?}", AgentMask::new(case.mask.clone()).event(event));
            let leaked = leak(&shown, &case.secrets, debug_inner);

            if shown.matches(&expected).count() != fields || leaked.is_some() {
                leaks.push(format!("{:?} -> {shown} {leaked:?}", case.text));
            }
        }

        for split in splits(&case.text).filter(|_| case.streamed) {
            for (path, shown) in streamed(&case, split) {
                let leaked = leak(&shown, &case.secrets, str::to_owned);

                if shown != case.expected || leaked.is_some() {
                    leaks.push(format!("{path} {split}: {:?} -> {shown:?}", case.text));
                }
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
