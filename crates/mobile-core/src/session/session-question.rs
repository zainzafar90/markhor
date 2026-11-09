use std::sync::Arc;

use markhor_contract::block::BlockKind;
use markhor_contract::question::{AnswerItem, QuestionAction, QuestionAnswerBody};
use markhor_contract::reply::ErrorCode;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_ask::{AnswerInput, QuestionChoice, QuestionDetail, QuestionItem};
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_ask::pending_question;
use crate::session::session_core::Session;
use crate::session::session_ids::{conversation_id, question_id};
use crate::wire::wire_api_reads::{self as reads, PAGE_LIMIT};
use crate::wire::wire_api_writes as writes;

const MAX_OTHER_CHARS: usize = 2_000;
const MAX_LABEL_CHARS: usize = 500;

fn clean(input: AnswerInput) -> Result<AnswerItem, CoreError> {
    let labels: Vec<String> = input
        .labels
        .into_iter()
        .map(|label| label.trim().to_owned())
        .filter(|label| !label.is_empty())
        .collect();

    let other = input
        .other
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());

    let too_long = other
        .as_ref()
        .is_some_and(|text| text.chars().count() > MAX_OTHER_CHARS)
        || labels
            .iter()
            .any(|label| label.chars().count() > MAX_LABEL_CHARS);

    if input.item_id.is_empty() || (labels.is_empty() && other.is_none()) || too_long {
        return Err(CoreError::invalid("Pick an answer, or skip the question."));
    }

    Ok(AnswerItem {
        question_id: input.item_id,
        labels,
        other,
    })
}

impl Session {
    pub async fn question_detail(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<QuestionDetail, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let page = self.guard(&transport, reads::blocks(&transport, id, PAGE_LIMIT).await)?;

        let Some(block) = pending_question(&page.blocks) else {
            self.request_refresh(0);

            return Err(CoreError::NotPending);
        };

        let BlockKind::Question {
            question_id,
            questions,
            ..
        } = &block.kind
        else {
            return Err(CoreError::internal("a pending question was not a question"));
        };

        let state = self.lock();
        let known = state.chat(chat);

        Ok(QuestionDetail {
            conversation_id: chat.to_owned(),
            question_id: question_id.to_string(),
            chat_title: known.map_or("Chat".to_owned(), |each| each.title.clone()),
            project_name: known.and_then(|each| state.project_name(each)),
            agent: known.map_or(AgentKind::Claude, |each| agent_kind(each.harness)),
            items: questions
                .iter()
                .map(|item| QuestionItem {
                    id: item.id.clone(),
                    header: item.header.clone(),
                    question: item.question.clone(),
                    options: item
                        .options
                        .iter()
                        .map(|o| QuestionChoice {
                            label: o.label.clone(),
                            description: o.description.clone(),
                        })
                        .collect(),
                    multi_select: item.multi_select,
                    allow_other: item.allow_other,
                })
                .collect(),
        })
    }

    pub async fn answer_question(
        self: &Arc<Self>,
        question: &str,
        answers: Vec<AnswerInput>,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        self.check_ticket(ticket)?;

        let items = answers
            .into_iter()
            .map(clean)
            .collect::<Result<Vec<_>, _>>()?;

        if items.is_empty() {
            return Err(CoreError::invalid("Pick an answer, or skip the question."));
        }

        self.send_answer(
            question,
            QuestionAnswerBody {
                action: QuestionAction::Answer,
                answers: items,
            },
            ticket,
        )
        .await
    }

    pub async fn skip_question(
        self: &Arc<Self>,
        question: &str,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        self.send_answer(
            question,
            QuestionAnswerBody {
                action: QuestionAction::Skip,
                answers: Vec::new(),
            },
            ticket,
        )
        .await
    }

    async fn send_answer(
        self: &Arc<Self>,
        question: &str,
        body: QuestionAnswerBody,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = question_id(question)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let result = writes::answer_question(&transport, id, &body).await;

        self.request_refresh(0);

        match result {
            Err(failure) if failure.code() == Some(ErrorCode::QuestionAnswered) => {
                Err(CoreError::NotPending)
            }
            other => self.guard(&transport, other).map(|_| ()),
        }
    }
}
