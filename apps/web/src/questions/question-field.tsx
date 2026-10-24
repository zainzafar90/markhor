import { useId, type ReactElement } from "react";

import type { AgentQuestion } from "../contract/question-contract.ts";
import { acceptsOther, type DraftEntry } from "./question-draft.ts";

const MAX_KEY = 9;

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
  const otherId = useId();
  const type = question.multi_select ? "checkbox" : "radio";
  const hasOptions = question.options.length > 0;

  return (
    <fieldset className="question-field" disabled={disabled}>
      <legend className="question-legend">
        <span className="question-header">{question.header}</span>
        <span className="question-text">{question.question}</span>
        {question.multi_select && <span className="question-hint">Pick any</span>}
      </legend>
      {hasOptions && (
        <div className="question-options">
          {question.options.map((option, index) => {
            const number = firstNumber + index;

            return (
              <label key={option.label} className="question-option">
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
        </div>
      )}
      {acceptsOther(question) && (
        <div className="question-other">
          <label htmlFor={otherId}>{hasOptions ? "Other" : "Your answer"}</label>
          <input
            id={otherId}
            type="text"
            className="question-other-input"
            value={entry.other}
            autoComplete="off"
            onChange={(event) => props.onOther(event.target.value)}
          />
        </div>
      )}
    </fieldset>
  );
}
