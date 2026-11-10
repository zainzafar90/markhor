import { useEffect, useState } from "react";

import { problemText } from "./desktop-prefs.ts";
import { updateAction, updatesPart, type UpdateState } from "./desktop-updates.ts";

export function useUpdates(): { state: UpdateState | null; act(): void } {
  const [state, setState] = useState<UpdateState | null>(null);

  useEffect(() => {
    updatesPart()
      ?.state()
      .then(setState, (error: unknown) => setState(failure(error)));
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
