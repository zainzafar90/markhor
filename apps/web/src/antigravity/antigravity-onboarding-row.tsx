import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { StatusRing } from "../status/status-ring.tsx";
import { AntigravityAction } from "./antigravity-actions.tsx";
import { antigravityRow } from "./antigravity-model.ts";
import { useAntigravity } from "./use-antigravity.ts";

const NAME = "Antigravity";

function ringOf(tone: string): "done" | "needs_you" | "queued" {
  switch (tone) {
    case "ok": {
      return "done";
    }
    case "muted": {
      return "queued";
    }
    default: {
      return "needs_you";
    }
  }
}

/* the same row shape as the other agents in the setup step */
export function AntigravityOnboardingRow(props: { session: AppSession }): ReactElement | null {
  const control = useAntigravity(props.session);
  const { view } = control;

  if (view === undefined) {
    return null;
  }

  const row = antigravityRow(view);

  return (
    <li className="onboarding-row onboarding-agent" data-status={view.status}>
      <span className="onboarding-row-name">
        <HarnessMark harness="acp" acpAgent="antigravity" label={NAME} size={14} />
        {NAME}
        {view.version !== null && <span className="onboarding-version">{view.version}</span>}
      </span>
      <span className="onboarding-row-status">
        <StatusRing status={ringOf(row.tone)} decorative />
        {row.label}
      </span>
      <div className="onboarding-row-actions">
        <AntigravityAction row={row} control={control} />
      </div>
      {row.note !== null && <p className="onboarding-row-detail onboarding-note">{row.note}</p>}
    </li>
  );
}
