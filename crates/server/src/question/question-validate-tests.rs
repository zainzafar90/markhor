#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::question::{
    AgentQuestion, AnswerItem, QuestionAction, QuestionAnswerBody, QuestionOption, QuestionStatus,
};
use markhor_contract::reply::ErrorCode;

use super::{OTHER_MAX_CHARS, settled_reply, validated_status};

fn question(id: &str, multi_select: bool, allow_other: bool) -> AgentQuestion {
    let option = |label: &str| QuestionOption {
        label: label.to_owned(),
        description: String::new(),
    };

    AgentQuestion {
        id: id.to_owned(),
        header: "Header".to_owned(),
        question: "Which?".to_owned(),
        options: vec![option("A"), option("B")],
        multi_select,
        allow_other,
    }
}

fn item(question_id: &str, labels: &[&str], other: Option<&str>) -> AnswerItem {
    AnswerItem {
        question_id: question_id.to_owned(),
        labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        other: other.map(str::to_owned),
    }
}

fn answer(answers: Vec<AnswerItem>) -> QuestionAnswerBody {
    QuestionAnswerBody {
        action: QuestionAction::Answer,
        answers,
    }
}

fn set() -> Vec<AgentQuestion> {
    vec![question("one", false, true), question("many", true, false)]
}

fn rejected(body: QuestionAnswerBody) -> Option<ErrorCode> {
    validated_status(&set(), &body)
        .err()
        .map(|error| error.code())
}

#[test]
fn a_complete_answer_and_a_bare_skip_are_valid() {
    let body = answer(vec![
        item("one", &[], Some("C")),
        item("many", &["A", "B"], None),
    ]);

    let skip = QuestionAnswerBody {
        action: QuestionAction::Skip,
        answers: Vec::new(),
    };

    assert_eq!(
        validated_status(&set(), &body).ok(),
        Some(QuestionStatus::Answered)
    );

    assert_eq!(
        validated_status(&set(), &skip).ok(),
        Some(QuestionStatus::Skipped)
    );
}

#[test]
fn every_broken_rule_is_invalid() {
    let many = || item("many", &["A"], None);
    let long = "x".repeat(OTHER_MAX_CHARS + 1);

    let cases = [
        answer(vec![item("one", &["Z"], None), many()]),
        answer(vec![item("one", &["A"], None)]),
        answer(vec![
            item("one", &["A"], None),
            many(),
            item("ghost", &["A"], None),
        ]),
        answer(vec![
            item("one", &["A"], None),
            item("many", &[], Some("x")),
        ]),
        answer(vec![item("one", &["A", "B"], None), many()]),
        answer(vec![item("one", &["A"], Some("x")), many()]),
        answer(vec![item("one", &[], None), many()]),
        answer(vec![item("one", &[], Some(&long)), many()]),
        answer(vec![item("one", &[], Some("  ")), many()]),
        answer(vec![item("one", &["A"], None), item("many", &[], None)]),
        answer(vec![
            item("one", &["A"], None),
            item("many", &["A", "A"], None),
        ]),
        answer(vec![item("one", &["A"], None), many(), many()]),
        QuestionAnswerBody {
            action: QuestionAction::Skip,
            answers: vec![many()],
        },
    ];

    for (index, body) in cases.into_iter().enumerate() {
        assert_eq!(rejected(body), Some(ErrorCode::Invalid), "case {index}");
    }
}

#[test]
fn other_at_the_limit_is_valid() {
    let limit = "é".repeat(OTHER_MAX_CHARS);

    let body = answer(vec![
        item("one", &[], Some(&limit)),
        item("many", &["B"], None),
    ]);

    assert_eq!(rejected(body), None);
}

#[test]
fn only_the_same_answer_replays() {
    let first = vec![item("one", &["A"], None)];
    let other = vec![item("one", &["B"], None)];
    let answered = QuestionStatus::Answered;

    assert_eq!(
        settled_reply((answered, &first), (answered, &first)).ok(),
        Some(answered)
    );

    for (stored, requested) in [
        ((answered, first.as_slice()), (answered, other.as_slice())),
        ((answered, &first), (QuestionStatus::Skipped, &[])),
        (
            (QuestionStatus::Expired, &[]),
            (QuestionStatus::Skipped, &[]),
        ),
        ((QuestionStatus::Expired, &first), (answered, &first)),
    ] {
        let code = settled_reply(stored, requested).err().map(|e| e.code());

        assert_eq!(code, Some(ErrorCode::QuestionAnswered));
    }
}
