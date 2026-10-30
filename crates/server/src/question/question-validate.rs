use std::collections::HashSet;

use markhor_contract::question::{
    AgentQuestion, AnswerItem, QuestionAction, QuestionAnswerBody, QuestionStatus,
};
use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::question::row::status_text;

pub const OTHER_MAX_CHARS: usize = 2_000;

/* every question answered once, from its options */
pub fn validated_status(
    questions: &[AgentQuestion],
    body: &QuestionAnswerBody,
) -> Result<QuestionStatus, OpError> {
    if body.action == QuestionAction::Skip {
        if !body.answers.is_empty() {
            return Err(OpError::invalid("skip takes no answers"));
        }

        return Ok(QuestionStatus::Skipped);
    }

    let mut answered = HashSet::new();

    for item in &body.answers {
        let Some(question) = questions.iter().find(|q| q.id == item.question_id) else {
            return Err(OpError::invalid(
                "an answer names a question that was not asked",
            ));
        };

        if !answered.insert(question.id.as_str()) {
            return Err(OpError::invalid(format!(
                "question {} is answered twice",
                question.id
            )));
        }

        check_item(question, item)?;
    }

    if let Some(missing) = questions.iter().find(|q| !answered.contains(q.id.as_str())) {
        return Err(OpError::invalid(format!(
            "question {} has no answer",
            missing.id
        )));
    }

    Ok(QuestionStatus::Answered)
}

fn check_item(question: &AgentQuestion, item: &AnswerItem) -> Result<(), OpError> {
    let id = &question.id;

    if let Some(other) = &item.other {
        if !question.allow_other {
            return Err(OpError::invalid(format!(
                "question {id} does not allow other"
            )));
        }

        if other.trim().is_empty() || other.chars().count() > OTHER_MAX_CHARS {
            return Err(OpError::invalid(format!(
                "other for question {id} must be 1 to {OTHER_MAX_CHARS} characters"
            )));
        }
    }

    let mut labels = HashSet::new();

    for label in &item.labels {
        if !question.options.iter().any(|option| &option.label == label) {
            return Err(OpError::invalid(format!(
                "question {id} has no such option"
            )));
        }

        if !labels.insert(label) {
            return Err(OpError::invalid(format!("question {id} repeats an option")));
        }
    }

    let choices = item.labels.len() + usize::from(item.other.is_some());

    if !question.multi_select && choices != 1 {
        return Err(OpError::invalid(format!(
            "question {id} takes exactly one choice"
        )));
    }

    if question.multi_select && choices == 0 {
        return Err(OpError::invalid(format!(
            "question {id} needs at least one choice"
        )));
    }

    Ok(())
}

/* first answer counts; the same one replays */
pub fn settled_reply(
    stored: (QuestionStatus, &[AnswerItem]),
    requested: (QuestionStatus, &[AnswerItem]),
) -> Result<QuestionStatus, OpError> {
    if stored == requested {
        return Ok(stored.0);
    }

    Err(OpError::rejected(
        ErrorCode::QuestionAnswered,
        format!("question was already {}", status_text(stored.0)),
    ))
}

#[cfg(test)]
#[path = "question-validate-tests.rs"]
mod tests;
