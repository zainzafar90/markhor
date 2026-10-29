use crate::chat::chat_project_bits::{ended, items, send_state, tokens, view};
use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::event::ApprovalStatus;
use zenro_contract::handoff::SwitchKind;
use zenro_contract::question::QuestionStatus;

use crate::chat::chat_project::Env;
use crate::ffi::ffi_records_chat::{AskState, RowBody, SendState};
use crate::rich::rich_stream::render;

pub fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();

    line.trim().chars().take(80).collect()
}

fn user_state(status: CommandStatus, block: &Block, env: &Env) -> SendState {
    let uncertain = block
        .command_id
        .is_some_and(|id| env.uncertain.contains(&id.to_string()));

    match send_state(status) {
        SendState::Cancelled if uncertain => SendState::CancelledUnknown,
        other => other,
    }
}

pub fn single(block: &Block, env: &mut Env) -> Option<RowBody> {
    let id = block.block_id.0.as_str();

    Some(match &block.kind {
        BlockKind::UserText {
            text,
            status,
            attachments,
            sent_at,
            ..
        } => RowBody::User {
            text: text.clone(),
            attachments: attachments.iter().map(view).collect(),
            state: user_state(*status, block, env),
            command_id: block.command_id.map(|each| each.to_string()),
            sent_at: sent_at.clone(),
        },
        BlockKind::AssistantText { text } => {
            let live = env.streaming == Some(id);
            let blocks = if live {
                env.streams
                    .entry(id.to_owned())
                    .or_default()
                    .render(text, true)
            } else {
                env.streams.remove(id);
                render(text, false)
            };

            RowBody::Assistant {
                blocks,
                streaming: live,
            }
        }
        BlockKind::Reasoning { text } => RowBody::Reasoning {
            summary: first_line(text),
            text: text.clone(),
        },
        BlockKind::RunStatus {
            status,
            error,
            reason,
        } => {
            let (kind, label) = ended(*status, error, *reason);

            RowBody::RunEnd { kind, label }
        }
        BlockKind::Notice { text } => RowBody::Notice { text: text.clone() },
        BlockKind::Approval {
            approval_id,
            tool_name,
            summary,
            status,
        } => RowBody::Approval {
            conversation_id: env.chat.to_owned(),
            approval_id: approval_id.to_string(),
            tool_name: tool_name.clone(),
            summary: summary.clone(),
            state: match status {
                ApprovalStatus::Pending => AskState::Pending,
                ApprovalStatus::Allowed => AskState::Allowed,
                ApprovalStatus::Denied => AskState::Denied,
                ApprovalStatus::Expired => AskState::Expired,
            },
        },
        BlockKind::Question {
            question_id,
            questions,
            status,
            ..
        } => RowBody::Question {
            conversation_id: env.chat.to_owned(),
            question_id: question_id.to_string(),
            headline: questions
                .first()
                .map(|each| each.question.clone())
                .unwrap_or_default(),
            items: items(questions),
            state: match status {
                QuestionStatus::Pending => AskState::Pending,
                QuestionStatus::Answered => AskState::Answered,
                QuestionStatus::Skipped => AskState::Skipped,
                QuestionStatus::Expired => AskState::Expired,
            },
        },
        BlockKind::Compaction {
            before_tokens,
            after_tokens,
        } => RowBody::Compaction {
            label: match (before_tokens, after_tokens) {
                (None, None) => "Context compacted".to_owned(),
                _ => format!(
                    "Context compacted: {} to {} tokens",
                    tokens(*before_tokens),
                    tokens(*after_tokens)
                ),
            },
        },
        BlockKind::ForkSeam {
            source_conversation_id,
            source_title,
        } => RowBody::ForkSeam {
            source_conversation_id: source_conversation_id.to_string(),
            source_title: source_title.clone(),
        },
        BlockKind::AgentSwitch { facts } => {
            let agent = facts.agent.as_str();

            RowBody::AgentSwitch {
                label: match facts.switch_kind {
                    SwitchKind::Switched => format!("Switched to {agent} ({})", facts.model),
                    SwitchKind::Fresh | SwitchKind::StartedFresh => {
                        format!("Started fresh on {agent}")
                    }
                    SwitchKind::Moved => format!("Moved to {agent}"),
                },
            }
        }
        BlockKind::Tool { .. } => return None,
    })
}
