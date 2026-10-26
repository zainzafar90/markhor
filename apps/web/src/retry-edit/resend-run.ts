import { uuidV7 } from "../api/uuid-v7.ts";
import { failureMessage } from "../api/zenro-api.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import type { ResendOutcome } from "./resend-finish.ts";
import { resendRoute } from "./resend-route.ts";

export type ResendDeps = {
  api: Pick<RewindApi, "previewRewind" | "rewind">;
  chat: string;
  newestUserOrdinal(): number;
  onUnauthorized(): void;
  finish(text: string): ResendOutcome;
};

export type ResendStart =
  | { kind: "confirm"; prepared: PreparedRewind }
  | { kind: "done"; outcome: ResendOutcome }
  | { kind: "failed"; message: string };

/* ask first: the confirm and the one-click path share one preview */
export async function startResend(
  deps: ResendDeps,
  blockId: string,
  /* null: the turn's own text, as the server holds it */
  edited: string | null,
): Promise<ResendStart> {
  const expected = deps.newestUserOrdinal();
  const shown = await deps.api.previewRewind(deps.chat, blockId);

  if (shown.kind !== "ok") {
    return { kind: "failed", message: failureMessage(shown, deps.onUnauthorized) };
  }

  const route = resendRoute(shown.value);

  if (route.kind === "blocked") {
    return { kind: "failed", message: route.reason };
  }

  if (route.kind === "confirm") {
    return { kind: "confirm", prepared: { preview: shown.value, expected } };
  }

  const result = await deps.api.rewind(deps.chat, {
    command_id: uuidV7(),
    block_id: blockId,
    expected,
  });

  if (result.kind !== "ok") {
    return { kind: "failed", message: failureMessage(result, deps.onUnauthorized) };
  }

  return { kind: "done", outcome: deps.finish(edited ?? result.value.text) };
}
