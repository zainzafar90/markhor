use markhor_contract::block::{Block, BlockKind};
use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionStatus};

/* only settled questions; pending ones are not history */
pub fn is_settled_question(block: &Block) -> bool {
    block.rewound.is_none()
        && matches!(
            block.kind,
            BlockKind::Question {
                status: QuestionStatus::Answered | QuestionStatus::Skipped,
                ..
            }
        )
}

fn answer_text(answer: &AnswerItem) -> String {
    let mut parts = answer.labels.clone();

    parts.extend(answer.other.clone());

    parts.join(", ")
}

fn one_line(question: &AgentQuestion, answers: &[AnswerItem]) -> String {
    let answer = answers
        .iter()
        .find(|answer| answer.question_id == question.id)
        .map(answer_text)
        .filter(|text| !text.is_empty());

    match answer {
        Some(text) => format!("{} → {text}", question.question),
        None => format!("{} → no answer", question.question),
    }
}

pub fn question_notice(block: &Block) -> Option<String> {
    let BlockKind::Question {
        questions,
        status,
        answers,
        ..
    } = &block.kind
    else {
        return None;
    };

    if !is_settled_question(block) {
        return None;
    }

    let lines: Vec<String> = questions
        .iter()
        .map(|question| one_line(question, answers))
        .collect();
    let lead = if *status == QuestionStatus::Skipped {
        "Question skipped"
    } else {
        "Question"
    };

    Some(format!("{lead}: {}", lines.join("; ")))
}

#[cfg(test)]
#[path = "share-question-tests.rs"]
mod tests;
