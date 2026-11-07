import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { failureMessage } from "../api/markhor-api.ts";

type Phase = { kind: "idle" } | { kind: "asking" } | { kind: "failed"; message: string };

export function isWebUrl(url: string): boolean {
  return /^https?:\/\//i.test(url);
}

export function ConnectorAuthenticate(props: {
  conversationId: string;
  server: string;
}): ReactElement {
  const session = useAppSession();
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });

  async function authenticate(): Promise<void> {
    /* opened now so the popup blocker allows it */
    const tab = window.open("", "_blank");

    setPhase({ kind: "asking" });

    const result = await session.api.authenticateMcp(props.conversationId, props.server);

    if (result.kind === "ok" && isWebUrl(result.value.authorization_url) && tab !== null) {
      tab.opener = null;
      tab.location.href = result.value.authorization_url;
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
