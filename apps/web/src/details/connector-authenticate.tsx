import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { failureMessage } from "../api/markhor-api.ts";
import { inDesktopApp } from "../shell/shell-bridge.ts";
import { POPUP_BLOCKED, REMOTE_HINT, onHost, startDecision } from "./connector-sign-in-plan.ts";

type Phase = { kind: "idle" } | { kind: "asking" } | { kind: "failed"; message: string };

export function isWebUrl(url: string): boolean {
  return /^https?:\/\//i.test(url);
}

/* the desktop shell hands a new window's URL to the system browser */
function openSignIn(tab: Window | null, url: string): void {
  if (tab === null) {
    window.open(url, "_blank", "noopener,noreferrer");

    return;
  }

  tab.opener = null;
  tab.location.href = url;
}

export function ConnectorAuthenticate(props: {
  conversationId: string;
  server: string;
}): ReactElement {
  const session = useAppSession();
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });
  const desktop = inDesktopApp();

  if (!onHost(session.environment.key)) {
    return <p className="details-faint details-connector-hint">{REMOTE_HINT}</p>;
  }

  async function authenticate(): Promise<void> {
    /* browser tab opens now so the popup blocker allows it */
    const tab = desktop ? null : window.open("", "_blank");

    if (startDecision({ desktop, blankTab: tab !== null }) === "blocked") {
      setPhase({ kind: "failed", message: POPUP_BLOCKED });

      return;
    }

    setPhase({ kind: "asking" });

    const result = await session.api.authenticateMcp(props.conversationId, props.server);

    if (result.kind === "ok" && isWebUrl(result.value.authorization_url)) {
      openSignIn(tab, result.value.authorization_url);
      setPhase({ kind: "idle" });

      return;
    }

    tab?.close();
    setPhase({
      kind: "failed",
      message:
        result.kind === "ok"
          ? "Couldn't open the sign-in page"
          : failureMessage(result, session.reportUnauthorized),
    });
  }

  return (
    <div className="details-connector-hint">
      <button
        type="button"
        className="details-text-button"
        disabled={phase.kind === "asking"}
        onClick={() => void authenticate()}
      >
        Authenticate
      </button>
      {phase.kind === "failed" && (
        <span className="details-faint" role="status">
          {" "}
          {phase.message}
        </span>
      )}
    </div>
  );
}
