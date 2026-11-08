import type { ReactElement } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import "../styles/schedule.css";
import "../styles/usage-summary.css";
import { ScheduleBody } from "./schedule-body.tsx";

export function ScheduleView(props: {
  envKey: string;
  onOpenDrawer: (() => void) | null;
  onOpenChat(id: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);
  const label = session?.environment.label ?? "unknown server";

  return (
    <>
      <PaneHeader title={`Schedule · ${label}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body schedule-view">
        {session ? (
          <ScheduleBody
            session={session}
            onOpenChat={props.onOpenChat}
            onOpenWorktrees={props.onOpenWorktrees}
          />
        ) : (
          <p className="view-note" role="alert">
            That server isn't paired in this browser.
          </p>
        )}
      </div>
    </>
  );
}
