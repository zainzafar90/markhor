import { useState, type ReactElement } from "react";

import { usePrScope } from "../../pane/pr-scope.ts";
import { hostActions, type HostAction } from "./pr-host-action-model.ts";
import { prWriteAllowed } from "../pr-write-allowed.ts";
import type { PrWriter } from "../pr-write-state.ts";

/* update, delete, revert and approve: explicit clicks only */
export function PrHostActions(props: { writer: PrWriter }): ReactElement | null {
  const scope = usePrScope();
  const { writer } = props;
  const [asking, setAsking] = useState<HostAction | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const actions = hostActions(scope.detail.header.state, scope.number);
  const locked = !prWriteAllowed(scope.online, writer.state.kind === "sending");

  async function send(action: HostAction): Promise<void> {
    setAsking(null);
    setNote(null);

    if (await writer.send({ kind: action.kind }, scope.head)) {
      setNote(action.done);
    }
  }

  if (actions.length === 0) {
    return null;
  }

  return (
    <div className="pr-host-actions">
      {actions.map((action) => (
        <button
          key={action.kind}
          type="button"
          className="button small"
          disabled={locked}
          title={scope.online ? undefined : `${scope.envLabel} is offline.`}
          onClick={() => (action.confirm === null ? void send(action) : setAsking(action))}
        >
          {action.label}
        </button>
      ))}
      {asking !== null && (
        <div className="pr-manage-confirm" role="alertdialog" aria-label={asking.label}>
          <p>{asking.confirm}</p>
          <button type="button" className="button small" onClick={() => setAsking(null)}>
            Cancel
          </button>
          <button
            type="button"
            className="button small primary"
            disabled={locked}
            onClick={() => void send(asking)}
          >
            {asking.label}
          </button>
        </div>
      )}
      {note !== null && writer.state.kind === "done" && (
        <p className="panel-muted" role="status">
          {note}
        </p>
      )}
    </div>
  );
}
