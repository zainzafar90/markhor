import type { ApiResult } from "../api/api-result.ts";
import type { RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { UnsentStore } from "./resend-unsent-store.ts";

export type ResendRewind = (
  request: RewindRequest,
  /* null: the rewind's own text */
  text: string | null,
  /* retries send under the shared derived id */
  sendId?: string,
  /* kept so a restart still resumes */
  retryOf?: string,
  /* copies of the old files */
  attachments?: readonly string[],
  /* the original send's choice */
  extras?: { imagesAsFiles: boolean },
) => Promise<ApiResult<RewindReply>>;

const NOT_KEPT =
  "This browser could not keep your text safe, so nothing was changed. Free some space and try again.";

/* 5xx or lost reply may have run it */
export function surelyNotDone(result: ApiResult<RewindReply>): boolean {
  return result.kind === "rejected" && result.status < 500;
}

/* unsaved intent sent nothing: files stay staged */
export function filesTaken(result: ApiResult<RewindReply>): boolean {
  return !surelyNotDone(result) && !(result.kind === "unknown" && result.reason === NOT_KEPT);
}

/* request stored in its own record before sending */
export function resendRewind(
  deps: {
    api: Pick<RewindApi, "rewind">;
    unsent: Pick<UnsentStore, "begin" | "remove">;
    /* the record now owns the files */
    held?: () => void;
    /* false keeps the intent: files not durable elsewhere */
    refused?: () => boolean;
  },
  chat: string,
): ResendRewind {
  return async (request, text, sendId, retryOf, attachments, extras) => {
    const held = deps.unsent.begin(chat, text, request, sendId, retryOf, attachments, extras);

    /* no durable intent, no mutation */
    if (held.kind === "unsaved") {
      deps.unsent.remove(chat, held.record.id);

      return { kind: "unknown", reason: NOT_KEPT };
    }

    deps.held?.();

    const result = await deps.api.rewind(chat, request);

    if (surelyNotDone(result) && (deps.refused?.() ?? true)) {
      deps.unsent.remove(chat, held.record.id);
    }

    return result;
  };
}
