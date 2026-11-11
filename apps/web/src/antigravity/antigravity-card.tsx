import type { ReactElement } from "react";

import { AgentRowShell } from "../agents/agent-row-shell.tsx";
import { AntigravityAction } from "./antigravity-actions.tsx";
import { AntigravityLink } from "./antigravity-link.tsx";
import { antigravityRow } from "./antigravity-model.ts";
import type { AntigravityControl } from "./use-antigravity.ts";
import type { AntigravityView } from "../contract/agent/antigravity-contract.ts";

const NAME = "Antigravity";

/* shown in the missing panel until installed */
export function antigravityMissing(view: AntigravityView): boolean {
  return view.status === "not_installed" || view.status === "unsupported";
}

export function AntigravityCard(props: {
  control: AntigravityControl;
  view: AntigravityView;
}): ReactElement {
  const { control, view } = props;
  const row = antigravityRow(view);
  const missing = antigravityMissing(view);

  return (
    <AgentRowShell
      harness="acp"
      acpAgent="antigravity"
      name={NAME}
      version={view.version}
      line={row.note}
      status={
        missing ? { label: "Not installed", tone: "muted" } : { label: row.label, tone: row.tone }
      }
      actions={<AntigravityAction row={row} control={control} />}
      below={
        <>
          {control.problem !== null && (
            <p className="form-error agent-note" role="alert">
              {control.problem}
            </p>
          )}
          <AntigravityLink control={control} />
        </>
      }
    />
  );
}
