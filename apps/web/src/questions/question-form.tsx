import { useState, type KeyboardEvent, type ReactElement } from "react";

import type { AgentQuestion, QuestionAnswerBody } from "../contract/question-contract.ts";
import type { QuestionCardView } from "./question-card-state.ts";
import {
  answerBody,
  canSubmit,
  entryOf,
  optionForKey,
  pickOption,
  setOther,
  SKIP_BODY,
  type QuestionDraft,
} from "./question-draft.ts";
import { QuestionField } from "./question-field.tsx";

function firstNumbers(questions: readonly AgentQuestion[]): number[] {
  let next = 1;

  return questions.map((question) => {
    const first = next;

    next += question.options.length;
    return first;
  });
}

function isTextInput(target: EventTarget): boolean {
  return target instanceof HTMLInputElement && target.type === "text";
}

export function QuestionForm(props: {
  questions: readonly AgentQuestion[];
  view: Extract<QuestionCardView, { kind: "pending" }>;
  onSend(body: QuestionAnswerBody): void;
}): ReactElement {
  const { questions, view } = props;
  const [draft, setDraft] = useState<QuestionDraft>({});
  const ready = canSubmit(questions, draft);
  const busy = view.sending !== null;
  const numbers = firstNumbers(questions);

  function submit(): void {
    if (ready && !busy) {
      props.onSend(answerBody(questions, draft));
    }
  }

  /* buttons keep their own Enter */
  function onKeyDown(event: KeyboardEvent<HTMLFormElement>): void {
    if (event.key === "Enter" && !(event.target instanceof HTMLButtonElement)) {
      event.preventDefault();
      submit();
      return;
    }

    const modified = event.metaKey || event.ctrlKey || event.altKey;
    const picked = optionForKey(questions, event.key);

    if (picked && !modified && !busy && !isTextInput(event.target)) {
      event.preventDefault();
      setDraft((current) => pickOption(current, picked.question, picked.label));
    }
  }

  return (
    <form
      className="question-form"
      tabIndex={-1}
      aria-keyshortcuts="1 2 3 4 5 6 7 8 9 Enter"
      onKeyDown={onKeyDown}
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      {questions.map((question, index) => (
        <QuestionField
          key={question.id}
          question={question}
          entry={entryOf(draft, question.id)}
          firstNumber={numbers[index] ?? 1}
          disabled={busy}
          onPick={(label) => setDraft((current) => pickOption(current, question, label))}
          onOther={(text) => setDraft((current) => setOther(current, question, text))}
        />
      ))}
      <div className="question-actions agent-card-actions">
        <button
          type="button"
          className="button question-button"
          aria-disabled={busy}
          aria-busy={view.sending === "skip"}
          onClick={() => !busy && props.onSend(SKIP_BODY)}
        >
          {view.sending === "skip" ? "Skipping…" : "Skip"}
        </button>
        <button
          type="submit"
          className="button primary question-button"
          aria-disabled={!ready || busy}
          aria-busy={view.sending === "answer"}
          aria-keyshortcuts="Meta+Enter Control+Enter"
        >
          {view.sending === "answer" ? "Submitting…" : "Submit"}
          <kbd className="kbd-chip" aria-hidden="true">
            ⌘
          </kbd>
          <kbd className="kbd-chip" aria-hidden="true">
            ↵
          </kbd>
        </button>
      </div>
      {view.error && (
        <p className="agent-card-note question-error" role="alert">
          The answer was not sent: {view.error}. Try again.
        </p>
      )}
    </form>
  );
}
