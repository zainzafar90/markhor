import type { ApiResult } from "../api/markhor-api.ts";
import type { RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { UnsentStore } from "./resend-unsent-store.ts";

export type ResendRewind = (
  request: RewindRequest,
  /* null: the rewind's own text */
  text: string | null,
  /* a retry of a failed run sends under the shared derived id */
  sendId?: string,
  /* kept so a restart still resumes */
  retryOf?: string,
) => Promise<ApiResult<RewindReply>>;

const NOT_KEPT =
  "This browser could not keep your text safe, so nothing was changed. Free some space and try again.";

/* a server fault or a lost reply may still have run it: keep the record */
export function surelyNotDone(result: ApiResult<RewindReply>): boolean {
  return result.kind === "rejected" && result.status < 500;
}

/* the request is stored, in its own record, before it is sent */
export function resendRewind(
  deps: { api: Pick<RewindApi, "rewind">; unsent: Pick<UnsentStore, "begin" | "remove"> },
  chat: string,
): ResendRewind {
  return async (request, text, sendId, retryOf) => {
    const held = deps.unsent.begin(chat, text, request, sendId, retryOf);

    /* no durable intent, no mutation */
    if (held.kind === "unsaved") {
      deps.unsent.remove(chat, held.record.id);

      return { kind: "unknown", reason: NOT_KEPT };
    }

    const result = await deps.api.rewind(chat, request);

    if (surelyNotDone(result)) {
      deps.unsent.remove(chat, held.record.id);
    }

    return result;
  };
}
