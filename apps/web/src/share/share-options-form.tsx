import { useId, type ReactElement } from "react";

import type { ShareFormat, ShareInclude } from "../contract/share-contract.ts";
import { Segmented } from "../ui/segmented.tsx";
import { rangeProblem, setInclude, type ShareOptions } from "./share-options.ts";
import type { TurnChoice, TurnChoices } from "./use-share-turns.ts";

const FORMATS = [
  { value: "markdown", label: "Markdown" },
  { value: "html", label: "HTML page" },
] as const;

const INCLUDES: ReadonlyArray<{ key: keyof ShareInclude; label: string }> = [
  { key: "tools", label: "Tool steps, one line each" },
  { key: "tool_output", label: "Tool output" },
  { key: "thinking", label: "Thinking" },
  { key: "images", label: "Image names" },
  { key: "bookmarks", label: "Bookmarks" },
];

function TurnSelect(props: {
  label: string;
  open: string;
  value: number | null;
  choices: readonly TurnChoice[];
  onPick(ordinal: number | null): void;
}): ReactElement {
  const id = useId();
  const known = props.choices.some((choice) => choice.ordinal === props.value);

  return (
    <div className="form-field">
      <label htmlFor={id}>{props.label}</label>
      <select
        id={id}
        value={props.value === null ? "" : String(props.value)}
        onChange={(event) =>
          props.onPick(event.target.value === "" ? null : Number(event.target.value))
        }
      >
        <option value="">{props.open}</option>
        {props.value !== null && !known && <option value={props.value}>This turn</option>}
        {props.choices.map((choice) => (
          <option key={choice.ordinal} value={choice.ordinal}>
            {choice.label}
          </option>
        ))}
      </select>
    </div>
  );
}

export function ShareOptionsForm(props: {
  options: ShareOptions;
  turns: TurnChoices;
  onChange(options: ShareOptions): void;
}): ReactElement {
  const { options } = props;
  const choices = props.turns.kind === "ready" ? props.turns.choices : [];
  const problem = rangeProblem(options.range);

  return (
    <div className="share-form">
      <Segmented
        label="Format"
        options={FORMATS}
        value={options.format}
        onChange={(format: ShareFormat) => props.onChange({ ...options, format })}
      />
      <fieldset className="share-range">
        <legend>Range</legend>
        <TurnSelect
          label="From"
          open="Start of chat"
          value={options.range.from}
          choices={choices}
          onPick={(from) => props.onChange({ ...options, range: { ...options.range, from } })}
        />
        <TurnSelect
          label="To"
          open="End of chat"
          value={options.range.to}
          choices={choices}
          onPick={(to) => props.onChange({ ...options, range: { ...options.range, to } })}
        />
        {props.turns.kind === "failed" && (
          <p className="share-note" role="status">
            The turn list could not be loaded, so the range stays as set.
          </p>
        )}
        {problem !== null && (
          <p className="form-error" role="alert">
            {problem}
          </p>
        )}
      </fieldset>
      <fieldset className="share-include">
        <legend>Include</legend>
        {INCLUDES.map(({ key, label }) => {
          const blocked = key === "tool_output" && !options.include.tools;

          return (
            <label
              key={key}
              className="modal-check"
              title={blocked ? "Needs tool steps" : undefined}
            >
              <input
                type="checkbox"
                checked={options.include[key]}
                disabled={blocked}
                onChange={(event) => props.onChange(setInclude(options, key, event.target.checked))}
              />
              <span>{label}</span>
            </label>
          );
        })}
      </fieldset>
    </div>
  );
}
