import { describeFailure, type ApiResult } from "../api/zenro-api.ts";
import type { PreviewSlot, PreviewSlotReply } from "../contract/preview-contract.ts";

export type OpenOutcome =
  | { kind: "open"; slot: PreviewSlot }
  | { kind: "confirm" }
  | { kind: "off" }
  | { kind: "failed"; message: string };

/* what the pane does with the server's answer to "open this port" */
export function openOutcome(result: ApiResult<PreviewSlotReply>): OpenOutcome {
  if (result.kind === "ok") {
    return { kind: "open", slot: result.value.slot };
  }

  if (result.kind === "rejected" && result.error.error === "confirm_required") {
    return { kind: "confirm" };
  }

  if (result.kind === "rejected" && result.error.error === "preview_off") {
    return { kind: "off" };
  }

  return { kind: "failed", message: describeFailure(result) };
}

export function chipText(server: { label: string; port: number }): string {
  return `${server.label} · ${server.port}`;
}

export function stoppedText(slot: PreviewSlot): string {
  return `${slot.label} · ${slot.upstream_port} stopped`;
}
