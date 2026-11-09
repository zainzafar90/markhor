import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { SessionRow } from "../contract/transfer/session-import-contract.ts";
import { useAccounts } from "../accounts/use-accounts.ts";
import { useNow } from "../conversations/use-now.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { SessionRowButton } from "./session-row.tsx";
import { accountNote } from "./session-row-model.ts";
import { useSessionPages } from "./use-session-pages.ts";

export function SessionList(props: {
  session: AppSession;
  projectId: string;
  harness: Harness;
  onPick(row: SessionRow): void;
}): ReactElement {
  const pages = useSessionPages(props.session, props.projectId, props.harness);
  const now = useNow();
  const accounts = useAccounts(true);
  const agent = HARNESS_LABEL[props.harness];

  if (pages.kind === "loading") {
    return (
      <p className="modal-text muted" role="status">
        Reading {agent} sessions…
      </p>
    );
  }

  if (pages.kind === "failed") {
    return (
      <div className="modal-text" role="alert">
        <p>Can't list sessions: {pages.message}</p>
        <button type="button" className="button small" onClick={pages.retry}>
          Try again
        </button>
      </div>
    );
  }

  return (
    <>
      <p className="session-host muted">
        {agent} sessions on <strong>{pages.host}</strong> for this folder
      </p>
      {pages.rows.length === 0 ? (
        <p className="modal-text muted">No {agent} sessions were started in this folder.</p>
      ) : (
        <ul className="session-list">
          {pages.rows.map((row) => (
            <SessionRowButton
              key={row.native_session_id}
              row={row}
              now={now}
              account={accountNote(row, props.harness, accounts)}
              onPick={props.onPick}
            />
          ))}
        </ul>
      )}
      {pages.more && (
        <button
          type="button"
          className="button small session-more"
          disabled={pages.loadingMore}
          onClick={pages.more}
        >
          {pages.loadingMore ? "Loading…" : "Show older sessions"}
        </button>
      )}
    </>
  );
}
