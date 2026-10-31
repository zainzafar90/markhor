import { useId, type ReactElement } from "react";

import type { AgentQuestion } from "../contract/run/question-contract.ts";
import { acceptsOther, type DraftEntry } from "./question-draft.ts";

const MAX_KEY = 9;

function OtherRow(props: {
  question: AgentQuestion;
  entry: DraftEntry;
  onOther(text: string): void;
}): ReactElement {
  const { question, entry } = props;
  const otherId = useId();
  const hasOptions = question.options.length > 0;
  const filled = entry.other.trim() !== "";
  const shape = question.multi_select ? "square" : "round";

  return (
    <div className="question-row question-other">
      <label htmlFor={otherId} className="question-other-label">
        {hasOptions && (
          <span
            className={`question-mark question-mark-${shape}`}
            data-on={filled ? "true" : undefined}
            aria-hidden="true"
          />
        )}
        {hasOptions ? "Other" : "Your answer"}
      </label>
      <input
        id={otherId}
        type="text"
        className="question-other-input"
        value={entry.other}
        autoComplete="off"
        placeholder={hasOptions ? "Type your own answer" : undefined}
        onChange={(event) => props.onOther(event.target.value)}
      />
    </div>
  );
}

export function QuestionField(props: {
  question: AgentQuestion;
  entry: DraftEntry;
  firstNumber: number;
  disabled: boolean;
  onPick(label: string): void;
  onOther(text: string): void;
}): ReactElement {
  const { question, entry, firstNumber, disabled } = props;
  const name = useId();
  const type = question.multi_select ? "checkbox" : "radio";

  return (
    <fieldset className="question-field" disabled={disabled}>
      <legend className="question-band agent-card-band">
        <span className="question-header">{question.header}</span>
        <span className="question-text">{question.question}</span>
        {question.multi_select && <span className="question-hint">Pick any</span>}
      </legend>
      {question.options.map((option, index) => {
        const number = firstNumber + index;

        return (
          <label key={option.label} className="question-row question-option">
            <input
              type={type}
              name={name}
              checked={entry.labels.includes(option.label)}
              onChange={() => props.onPick(option.label)}
            />
            <span className="question-option-body">
              <span className="question-option-label">{option.label}</span>
              {option.description && (
                <span className="question-option-description">{option.description}</span>
              )}
            </span>
            {number <= MAX_KEY && (
              <kbd className="question-key" aria-hidden="true">
                {number}
              </kbd>
            )}
          </label>
        );
      })}
      {acceptsOther(question) && (
        <OtherRow question={question} entry={entry} onOther={props.onOther} />
      )}
    </fieldset>
  );
}
