import type { ReactElement } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import "../styles/agents.css";
import "../styles/usage-summary.css";
import { AgentsBody } from "./agents-body.tsx";

export function AgentsView(props: {
  envKey: string;
  /* the open chat on this server, whose terminal sign-in can use */
  chatId: string | null;
  onOpenDrawer: (() => void) | null;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);
  const label = session?.environment.label ?? "unknown server";

  return (
    <>
      <PaneHeader title={`Agents · ${label}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body agents-view">
        {session ? (
          <AgentsBody
            session={session}
            chatId={props.chatId}
            onShowTerminal={props.onShowTerminal}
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
