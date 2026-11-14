use crate::chat::chat_project_bits::{ended, items, recovery_lines, send_state, tokens, view};
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::handoff::SwitchKind;
use markhor_contract::question::QuestionStatus;

use crate::chat::chat_project::Env;
use crate::ffi::ffi_records_chat::{AskState, RowBody, SendState};
use crate::inbox::inbox_agent::agent_kind;
use crate::rich::rich_stream::render;

pub fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();

    line.trim().chars().take(80).collect()
}

/* phones show a session grant as Allowed */
pub fn ask_state(status: ApprovalStatus) -> AskState {
    match status {
        ApprovalStatus::Pending => AskState::Pending,
        ApprovalStatus::Allowed | ApprovalStatus::AllowedSession => AskState::Allowed,
        ApprovalStatus::Denied => AskState::Denied,
        ApprovalStatus::Expired => AskState::Expired,
    }
}

/* a retried failure keeps no Retry link */
fn shown_state(block: &Block, status: CommandStatus, env: &Env) -> SendState {
    let retried = block
        .command_id
        .is_some_and(|id| env.retried.contains(&id.to_string()));

    match (retried, status) {
        (true, CommandStatus::Failed | CommandStatus::Interrupted) => SendState::Sent,
        _ => send_state(status),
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
            recovery,
            ran_by,
            ..
        } => RowBody::User {
            text: text.clone(),
            attachments: attachments.iter().map(view).collect(),
            state: shown_state(block, *status, env),
            command_id: block.command_id.map(|each| each.to_string()),
            sent_at: sent_at.clone(),
            recovery: recovery_lines(recovery.as_ref(), *status),
            agent: ran_by.as_ref().map(|each| agent_kind(each.harness)),
        },
        BlockKind::AssistantText { text } => {
            let live = env.streaming == Some(id);
            let blocks = if live {
                let held = env.rows.take_blocks(id);

                env.streams
                    .entry(id.to_owned())
                    .or_default()
                    .render_onto(text, true, held)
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
            ..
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
            origin,
            ..
        } => RowBody::Approval {
            conversation_id: env.chat.to_owned(),
            approval_id: approval_id.to_string(),
            tool_name: tool_name.clone(),
            summary: summary.clone(),
            state: ask_state(*status),
            origin: origin.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_grant_shows_as_allowed() {
        assert_eq!(ask_state(ApprovalStatus::AllowedSession), AskState::Allowed);
        assert_eq!(ask_state(ApprovalStatus::Allowed), AskState::Allowed);
        assert_eq!(ask_state(ApprovalStatus::Denied), AskState::Denied);
        assert_eq!(ask_state(ApprovalStatus::Expired), AskState::Expired);
        assert_eq!(ask_state(ApprovalStatus::Pending), AskState::Pending);
    }

    #[test]
    fn an_old_block_without_the_flag_still_decodes() {
        let old = r#"{"block_id":"apr:01920000-0000-7000-8000-00000000d001","ordinal":7,
            "command_id":null,"run_id":null,"kind":"approval",
            "approval_id":"01920000-0000-7000-8000-00000000d001","tool_name":"Bash",
            "summary":"ls","status":"allowed_session"}"#;
        let block: Block = serde_json::from_str(old).unwrap();

        assert!(matches!(
            block.kind,
            BlockKind::Approval {
                status: ApprovalStatus::AllowedSession,
                can_allow_session: false,
                ..
            }
        ));
    }
}
