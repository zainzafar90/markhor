import { useEffect, useState, type ReactElement } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { AgentQuestion, AnswerItem } from "../contract/question-contract.ts";
import "../styles/agent-card.css";
import { useNewestAwaiting } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { questionCardView } from "./question-card-state.ts";
import { answerSummary } from "./question-draft.ts";
import { QuestionForm } from "./question-form.tsx";
import { useQuestionAnswer } from "./use-question-answer.ts";

type QuestionBlock = Extract<Block, { kind: "question" }>;

/* text changes after mount so readers announce it */
function QuestionLive(props: { active: boolean }): ReactElement {
  const [text, setText] = useState("");

  useEffect(() => {
    const frame = requestAnimationFrame(() => setText(props.active ? "Answer needed" : ""));

    return () => cancelAnimationFrame(frame);
  }, [props.active]);

  return (
    <span className="visually-hidden" aria-live="polite">
      {text}
    </span>
  );
}

function ResolvedAnswers(props: {
  questions: readonly AgentQuestion[];
  answers: readonly AnswerItem[];
}): ReactElement {
  return (
    <dl className="question-resolved">
      {props.questions.map((question) => {
        const answer = props.answers.find((item) => item.question_id === question.id);

        return (
          <div key={question.id} className="question-resolved-row">
            <dt className="question-band agent-card-band">
              <span className="question-header">{question.header}</span>
              <span className="question-text">{question.question}</span>
            </dt>
            {answer && <dd className="question-answer">{answerSummary(answer)}</dd>}
          </div>
        );
      })}
    </dl>
  );
}

export function QuestionCard(props: {
  store: TranscriptStore;
  block: QuestionBlock;
}): ReactElement {
  const { store, block } = props;
  const { local, send } = useQuestionAnswer(store, block.block_id, block.question_id);
  const view = questionCardView(block, local);
  const newest = useNewestAwaiting(store) === block.block_id;
  const tone = view.kind === "resolved" ? view.status : "pending";
  const count = block.questions.length;
  const enter = view.kind === "pending" ? " agent-card-enter" : "";

  return (
    <div className="agent-card-block">
      <section
        className={`question agent-card question-${tone}${enter}`}
        aria-label={count === 1 ? "Question from the agent" : `${count} questions from the agent`}
        data-question-id={block.question_id}
      >
        <QuestionLive active={newest && view.kind === "pending"} />
        {view.kind === "pending" && (
          <QuestionForm questions={block.questions} view={view} onSend={send} />
        )}
        {view.kind === "checking" && (
          <>
            <ResolvedAnswers questions={block.questions} answers={[]} />
            <p className="agent-card-note" role="status">
              Checking the latest answer…
            </p>
          </>
        )}
        {view.kind === "resolved" && (
          <>
            <ResolvedAnswers questions={block.questions} answers={view.answers} />
            <p className={`agent-card-note question-state question-state-${tone}`}>{view.label}</p>
          </>
        )}
      </section>
      {view.kind === "pending" && <span className="attention-pill">Needs your input</span>}
    </div>
  );
}
