import type { ReactElement } from "react";

import type { ShareFormat, ShareInclude } from "../contract/transfer/share-contract.ts";
import { Segmented } from "../ui/segmented.tsx";
import { rangeProblem, setInclude, type ShareOptions } from "./share-options.ts";
import { ShareTurnSelect } from "./share-turn-select.tsx";
import type { TurnChoices } from "./use-share-turns.ts";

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

export function ShareOptionsForm(props: {
  envKey: string;
  conversationId: string;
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
        <ShareTurnSelect
          envKey={props.envKey}
          conversationId={props.conversationId}
          label="From"
          open="Start of chat"
          value={options.range.from}
          choices={choices}
          onPick={(from) => props.onChange({ ...options, range: { ...options.range, from } })}
        />
        <ShareTurnSelect
          envKey={props.envKey}
          conversationId={props.conversationId}
          label="To"
          open="End of chat"
          value={options.range.to}
          choices={choices}
          onPick={(to) => props.onChange({ ...options, range: { ...options.range, to } })}
        />
        {choices.some((choice) => choice.grouped) && (
          <p className="share-note">
            This large chat offers the first turn of each group. Each choice selects only the named
            turn, not the whole group.
          </p>
        )}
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
