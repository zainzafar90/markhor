import { useEffect, useState } from "react";

import { adoptFragmentToken, storeToken } from "./auth-token.ts";
import { claimPairing, takePairCode, type ClaimResult } from "./pair-claim.ts";

export type TokenState =
  | { kind: "present" }
  | { kind: "claiming"; code: string }
  | { kind: "missing"; reason: string | null };

/* a code works once, so dev reruns share it */
const claims = new Map<string, Promise<ClaimResult>>();
let linkCode: string | null | undefined;

function pageLinkCode(): string | null {
  if (linkCode === undefined) {
    linkCode = takePairCode(window.location, window.history);
  }

  return linkCode;
}

function claimOnce(code: string): Promise<ClaimResult> {
  const pending = claims.get(code) ?? claimPairing("", code);

  claims.set(code, pending);
  return pending;
}

function initialState(mock: boolean): TokenState {
  if (mock) {
    return { kind: "present" };
  }

  const code = pageLinkCode();

  if (code !== null) {
    return { kind: "claiming", code };
  }

  return adoptFragmentToken(window.location, window.history)
    ? { kind: "present" }
    : { kind: "missing", reason: null };
}

/* a #pair= link becomes this device's token */
export function useTokenState(mock: boolean): [TokenState, (state: TokenState) => void] {
  const [state, setState] = useState(() => initialState(mock));
  const code = state.kind === "claiming" ? state.code : null;

  useEffect(() => {
    if (code === null) {
      return;
    }

    let live = true;

    void claimOnce(code).then(async (result) => {
      if (!live) {
        return;
      }

      if (result.kind === "paired") {
        try {
          await storeToken(result.token);
        } catch (error) {
          setState({ kind: "missing", reason: String(error) });
          return;
        }

        if (!live) {
          return;
        }

        setState({ kind: "present" });
        return;
      }

      setState({ kind: "missing", reason: result.reason });
    });

    return () => {
      live = false;
    };
  }, [code]);

  return [state, setState];
}
