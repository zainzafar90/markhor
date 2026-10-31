import { createHttpCall, json } from "../api/http-call.ts";
import { readPairedDevice } from "../contract/conversation/hub-contract.ts";
import { describeError } from "../api/failure-text.ts";
import { lostReplyLead } from "../errors/workspace-error-copy.ts";

export type ClaimResult = { kind: "paired"; token: string } | { kind: "refused"; reason: string };

/* moves #pair= out of the address bar */
export function takePairCode(location: Location, history: History): string | null {
  const code = new URLSearchParams(location.hash.slice(1)).get("pair")?.trim();

  if (!code) {
    return null;
  }

  history.replaceState(history.state, "", `${location.pathname}${location.search}`);
  return code;
}

/* trades a one-use code for this device's own token */
export async function claimPairing(
  baseUrl: string,
  code: string,
  fetcher: typeof fetch = fetch,
): Promise<ClaimResult> {
  const call = createHttpCall({ baseUrl, token: () => null }, fetcher);
  const result = await call("POST", "/v1/pair", json(readPairedDevice), { code });

  switch (result.kind) {
    case "ok": {
      return { kind: "paired", token: result.value.token };
    }
    case "rejected": {
      return { kind: "refused", reason: describeError(result.error) };
    }
    case "unknown": {
      return {
        kind: "refused",
        reason: `${lostReplyLead(result, "that server")}. Open the link again.`,
      };
    }
  }
}
