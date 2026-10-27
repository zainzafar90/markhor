import type { ApiResult } from "../api/zenro-api.ts";
import type { RewindRequest } from "../contract/rewind-contract.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { UnsentStore } from "./resend-unsent-store.ts";

export type ResendRewind = (
  request: RewindRequest,
  /* null: the rewind's own text */
  text: string | null,
) => Promise<ApiResult<RewindReply>>;

const NOT_KEPT =
  "This browser could not keep your text safe, so nothing was changed. Free some space and try again.";

/* the request is stored before it is sent; a retry of the same turn reuses its id */
export function resendRewind(
  deps: { api: Pick<RewindApi, "rewind">; unsent: Pick<UnsentStore, "hold" | "clear" | "read"> },
  chat: string,
): ResendRewind {
  return async (request, text) => {
    const held = deps.unsent.read(chat)?.rewind;
    const body =
      held?.block_id === request.block_id ? { ...request, command_id: held.command_id } : request;

    /* no durable intent, no mutation */
    if (deps.unsent.hold(chat, text, body).kind === "unsaved") {
      deps.unsent.clear(chat);

      return { kind: "unknown", reason: NOT_KEPT };
    }

    const result = await deps.api.rewind(chat, body);

    /* a refusal means nothing happened; only this intent's record goes */
    if (
      result.kind === "rejected" &&
      deps.unsent.read(chat)?.rewind?.command_id === body.command_id
    ) {
      deps.unsent.clear(chat);
    }

    return result;
  };
}
