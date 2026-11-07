import { useEffect } from "react";

import type { Decision } from "../contract/run/approval-contract.ts";
import { approvalKeyAction } from "./approval-keys.ts";

/* only the key-owning card is active */
export function useApprovalKeys(
  active: boolean,
  offered: { session: boolean },
  onDecide: (decision: Decision) => void,
): void {
  const { session } = offered;

  useEffect(() => {
    if (!active) {
      return undefined;
    }

    const onKeyDown = (event: KeyboardEvent): void => {
      if (event.repeat || event.isComposing || event.defaultPrevented) {
        return;
      }

      if (event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }

      const decision = approvalKeyAction(event.key, event.target, { session });

      if (decision !== null) {
        event.preventDefault();
        onDecide(decision);
      }
    };

    window.addEventListener("keydown", onKeyDown);

    return () => window.removeEventListener("keydown", onKeyDown);
  }, [active, session, onDecide]);
}
