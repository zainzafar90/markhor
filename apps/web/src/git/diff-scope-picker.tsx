import type { ChangeEvent, ReactElement } from "react";

import type { TurnSummary } from "../contract/turn-diff-contract.ts";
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

  function change(event: ChangeEvent<HTMLSelectElement>): void {
    props.onChange({ ...scope, through: parseThrough(event.target.value) });
  }

  return (
    <label className="diff-scope-row">
      <span>Through</span>
      <select value={throughValue(scope.through)} onChange={change}>
        <option value="same">This turn only</option>
        {later.map((turn) => (
          <option key={turn.run_id} value={`${RUN_PREFIX}${turn.run_id}`}>
            {turnOptionLabel(turn)}
          </option>
        ))}
        <option value="now">Now</option>
      </select>
    </label>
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
      <label className="diff-scope-row">
        <span>Scope</span>
        <select
          value={scopeValue(scope)}
          onChange={(event) => props.onChange(parseScope(event.target.value))}
        >
          <option value="all">All changes (whole folder vs base)</option>
          {chatSpan(turns) !== null && (
            <option value="chat">This chat (from its first turn)</option>
          )}
          {turns.length > 0 && <option value="latest">{latestLabel(turns)}</option>}
          {newestFirst(turns).map((turn) => (
            <option key={turn.run_id} value={`${TURN_PREFIX}${turn.run_id}`}>
              {turnOptionLabel(turn)}
            </option>
          ))}
        </select>
      </label>
      {scope.kind === "turn" && (
        <ThroughSelect turns={turns} scope={scope} onChange={props.onChange} />
      )}
    </div>
  );
}
