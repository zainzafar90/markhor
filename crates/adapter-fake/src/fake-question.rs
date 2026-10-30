use markhor_contract::adapter::{AdapterEvent, QuestionAnswer, TurnEndStatus};
use markhor_contract::question::{AgentQuestion, QuestionOption};

use crate::fake_lock::lock;
use crate::fake_turn::{Flow, Turn};

pub const QUESTION_DIRECTIVE: &str = "[fake:question]";

enum Waited {
    Answer(Option<QuestionAnswer>),
    Interrupt(bool),
}

/* the set the directive asks */
pub fn sample_questions() -> Vec<AgentQuestion> {
    let option = |label: &str, description: &str| QuestionOption {
        label: label.to_owned(),
        description: description.to_owned(),
    };

    vec![AgentQuestion {
        id: "q1".to_owned(),
        header: "Approach".to_owned(),
        question: "Which test runner should I use?".to_owned(),
        options: vec![
            option("Vitest", "Fast, Vite-native"),
            option("Node test", "Built in, no dependency"),
        ],
        multi_select: false,
        allow_other: true,
    }]
}

/* "skipped", or each question's choices */
pub fn echo_answer(answer: &QuestionAnswer) -> String {
    if answer.skipped {
        return "skipped".to_owned();
    }

    let chosen: Vec<String> = answer
        .answers
        .iter()
        .map(|item| {
            let mut choices = item.labels.clone();

            choices.extend(item.other.clone());

            choices.join(", ")
        })
        .collect();

    format!("answered: {}", chosen.join("; "))
}

impl Turn {
    /* other ids are recorded, then still waited past */
    pub async fn await_answer(&mut self, native_id: &str) -> Flow {
        loop {
            let Some(answers) = self.answers.as_mut() else {
                self.exit_without_ended().await;

                return Flow::Stop;
            };
            let interrupt = &mut self.interrupt;
            let waited = tokio::select! {
                answer = answers.recv() => Waited::Answer(answer),
                requested = async { interrupt.wait_for(|requested| *requested).await.is_ok() } => {
                    Waited::Interrupt(requested)
                }
            };

            match waited {
                Waited::Answer(Some(answer)) => {
                    lock(&self.received_answers).push(answer.clone());

                    if answer.native_id != native_id {
                        continue;
                    }

                    return self
                        .send(AdapterEvent::TextDelta(echo_answer(&answer)))
                        .await;
                }
                Waited::Answer(None) => self.answers = None,
                Waited::Interrupt(requested) => {
                    if requested {
                        self.end(TurnEndStatus::Interrupted, None).await;
                    }

                    return Flow::Stop;
                }
            }
        }
    }
}
