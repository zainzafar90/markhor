import type { ReactElement } from "react";

import { SelectField } from "../ui/select-field.tsx";
import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import {
  chatSpan,
  laterTurns,
  latestLabel,
  newestFirst,
  parseScope,
  parseThrough,
  RUN_PREFIX,
  scopeValue,
  throughValue,
  TURN_PREFIX,
  type DiffScope,
} from "./diff-scope.ts";

const PROMPT_CHARS = 48;
function turnOptionLabel(turn: TurnSummary): string {
  const prompt = turn.prompt.slice(0, PROMPT_CHARS);

  return prompt === "" ? `Turn ${turn.number}` : `Turn ${turn.number} · ${prompt}`;
}

function ThroughSelect(props: {
  turns: readonly TurnSummary[];
  scope: Extract<DiffScope, { kind: "turn" }>;
  onChange(scope: DiffScope): void;
}): ReactElement | null {
  const { scope } = props;
  const later = laterTurns(props.turns, scope.runId);

  if (later.length === 0) {
    return null;
  }

  return (
    <div className="diff-scope-row">
      <span>Through</span>
      <SelectField
        compact
        label="Through"
        value={throughValue(scope.through)}
        choices={[
          { value: "same", label: "This turn only" },
          ...later.map((turn) => ({
            value: `${RUN_PREFIX}${turn.run_id}`,
            label: turnOptionLabel(turn),
          })),
          { value: "now", label: "Now" },
        ]}
        onChange={(value) => props.onChange({ ...scope, through: parseThrough(value) })}
      />
    </div>
  );
}

/* All changes, the newest turn, or any one turn, optionally through later ones */
export function DiffScopePicker(props: {
  scope: DiffScope;
  turns: readonly TurnSummary[];
  onChange(scope: DiffScope): void;
}): ReactElement {
  const { scope, turns } = props;

  return (
    <div className="diff-scope">
      <div className="diff-scope-row">
        <span>Scope</span>
        <SelectField
          compact
          label="Scope"
          value={scopeValue(scope)}
          choices={[
            { value: "all", label: "All changes (whole folder vs base)" },
            ...(chatSpan(turns) !== null
              ? [{ value: "chat", label: "This chat (from its first turn)" }]
              : []),
            ...(turns.length > 0 ? [{ value: "latest", label: latestLabel(turns) }] : []),
            ...newestFirst(turns).map((turn) => ({
              value: `${TURN_PREFIX}${turn.run_id}`,
              label: turnOptionLabel(turn),
            })),
          ]}
          onChange={(value) => props.onChange(parseScope(value))}
        />
      </div>
      {scope.kind === "turn" && (
        <ThroughSelect turns={turns} scope={scope} onChange={props.onChange} />
      )}
    </div>
  );
}
