import type { ReactElement } from "react";

import type { SessionRow } from "../contract/transfer/session-import-contract.ts";
import { relativeTime } from "../conversations/relative-time.ts";
import { formatSize, rowState } from "./session-row-model.ts";

/* one session; greyed rows say why */
export function SessionRowButton(props: {
  row: SessionRow;
  now: number;
  account: string | null;
  onPick(row: SessionRow): void;
}): ReactElement {
  const { row } = props;
  const state = rowState(row);
  const when = relativeTime(new Date(row.modified_ms).toISOString(), props.now) ?? "";

  return (
    <li>
      <button
        type="button"
        className="session-row"
        data-state={state.kind}
        disabled={state.kind === "greyed"}
        onClick={() => props.onPick(row)}
      >
        <span className="session-row-top">
          <span className="session-title">{row.title}</span>
          {state.kind === "in_markhor" && <span className="badge badge-green">In Markhor</span>}
          {row.maybe_open && <span className="badge badge-amber">Open in terminal</span>}
        </span>
        <span className="session-preview">
          {state.kind === "greyed" ? state.reason : (row.preview ?? "No prompt preview")}
        </span>
        <span className="session-meta tabular">
          {when} · {formatSize(row.size_bytes)}
          {props.account !== null && ` · ${props.account}`}
        </span>
      </button>
    </li>
  );
}
