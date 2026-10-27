import { uuidV7 } from "../api/uuid-v7.ts";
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

/* the request is stored before it is sent, and a retry reuses its id */
export function resendRewind(
  deps: { api: Pick<RewindApi, "rewind">; unsent: Pick<UnsentStore, "hold" | "clear" | "read"> },
  chat: string,
): ResendRewind {
  return async (request, text) => {
    const held = deps.unsent.read(chat)?.rewind;
    const sameTurn = held !== null && held !== undefined && held.block_id === request.block_id;
    const body = { ...request, command_id: sameTurn ? held.command_id : uuidV7() };

    deps.unsent.hold(chat, text, body);

    const result = await deps.api.rewind(chat, body);

    /* a refusal means nothing happened; anything else may have */
    if (result.kind === "rejected") {
      deps.unsent.clear(chat);
    }

    return result;
  };
}
