import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { AntigravityAction } from "./antigravity-actions.tsx";
import { AntigravityLink } from "./antigravity-link.tsx";
import { antigravityRow } from "./antigravity-model.ts";
import { useAntigravity } from "./use-antigravity.ts";

const NAME = "Antigravity";

/* older servers without the route show none */
export function AntigravityCard(props: { session: AppSession }): ReactElement | null {
  const control = useAntigravity(props.session);
  const { view } = control;

  if (view === undefined) {
    return null;
  }

  const row = antigravityRow(view);

  return (
    <li className="agents-card" aria-label={NAME}>
      <div className="agents-card-head">
        <h3 className="agents-name">
          <HarnessMark harness="acp" acpAgent="antigravity" label="" size={14} />
          {NAME}
        </h3>
        <span className={`status-chip agents-chip agents-chip-${row.tone}`}>{row.label}</span>
      </div>
      {row.note !== null && <p className="agents-fix">{row.note}</p>}
      {view.version !== null && (
        <dl className="agents-facts">
          <div>
            <dt>Version</dt>
            <dd className="tabular">{view.version}</dd>
          </div>
        </dl>
      )}
      <AntigravityLink control={control} />
      <div className="agents-actions">
        <AntigravityAction row={row} control={control} />
      </div>
    </li>
  );
}
