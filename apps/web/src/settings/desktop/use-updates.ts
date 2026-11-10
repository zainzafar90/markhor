import { useEffect, useState } from "react";

import { problemText } from "./desktop-prefs.ts";
import { keepBusy, updateAction, updatesPart, type UpdateState } from "./desktop-updates.ts";

export function useUpdates(): { state: UpdateState | null; act(): void } {
  const [state, setState] = useState<UpdateState | null>(null);

  useEffect(() => {
    function read(): void {
      updatesPart()
        ?.state()
        .then(
          (next) => setState((prev) => keepBusy(prev, next)),
          (error: unknown) => setState((prev) => keepBusy(prev, failure(error))),
        );
    }

    read();
    window.addEventListener("focus", read);

    return () => window.removeEventListener("focus", read);
  }, []);

  function act(): void {
    const part = updatesPart();
    const action = state === null ? null : updateAction(state);

    if (part === null || state === null || action === null) {
      return;
    }

    if (action === "restart") {
      part.restart().catch((error: unknown) => setState(failure(error)));
      return;
    }

    setState(
      action === "check"
        ? { kind: "checking" }
        : { kind: "downloading", version: state.kind === "available" ? state.version : "" },
    );
    part[action]().then(setState, (error: unknown) => setState(failure(error)));
  }

  return { state, act };
}

function failure(error: unknown): UpdateState {
  return { kind: "failed", reason: problemText(error) };
}
