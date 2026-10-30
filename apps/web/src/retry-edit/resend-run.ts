import { uuidV7 } from "../api/uuid-v7.ts";
import { failureMessage } from "../api/markhor-api.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import type { ResendOutcome } from "./resend-finish.ts";
import type { ResendRewind } from "./resend-rewind.ts";
import { resendRoute } from "./resend-route.ts";

export type ResendDeps = {
  api: Pick<RewindApi, "previewRewind">;
  rewind: ResendRewind;
  chat: string;
  newestUserOrdinal(): number;
  onUnauthorized(): void;
  /* Cancel was pressed: stop before any rewind */
  cancelled(): boolean;
  /* id: the rewind command whose record carries the text */
  finish(text: string, id: string): ResendOutcome;
};

export type ResendStart =
  | { kind: "confirm"; prepared: PreparedRewind }
  | { kind: "done"; outcome: ResendOutcome }
  | { kind: "failed"; message: string }
  | { kind: "cancelled" };

export async function startResend(
  deps: ResendDeps,
  blockId: string,
  /* null: use the server's text */
  edited: string | null,
): Promise<ResendStart> {
  const expected = deps.newestUserOrdinal();
  const shown = await deps.api.previewRewind(deps.chat, blockId);

  if (deps.cancelled()) {
    return { kind: "cancelled" };
  }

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

  const commandId = uuidV7();
  const result = await deps.rewind({ command_id: commandId, block_id: blockId, expected }, edited);

  if (result.kind !== "ok") {
    return { kind: "failed", message: failureMessage(result, deps.onUnauthorized) };
  }

  return { kind: "done", outcome: deps.finish(edited ?? result.value.text, commandId) };
}
