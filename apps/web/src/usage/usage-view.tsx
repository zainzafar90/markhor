import type { ReactElement } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import "../styles/usage-limits.css";
import "../styles/usage-meter.css";
import "../styles/usage-summary.css";
import { UsageLimitsSection } from "./usage-limits-section.tsx";
import { UsageSummarySection } from "./usage-summary-section.tsx";

export function UsageView(props: {
  envKey: string;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);
  const label = session?.environment.label ?? "unknown server";

  return (
    <>
      <PaneHeader title={`Usage · ${label}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body usage-view">
        {session ? (
          <>
            <UsageLimitsSection session={session} />
            <UsageSummarySection session={session} />
          </>
        ) : (
          <p className="view-note" role="alert">
            That server isn't paired in this browser.
          </p>
        )}
      </div>
    </>
  );
}
