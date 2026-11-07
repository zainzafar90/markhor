import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { PreviewSlot, PreviewSlotReply } from "../contract/workspace/preview-contract.ts";
import type { PreviewView } from "./use-preview-view.ts";

type OpenOutcome =
  | { kind: "open"; slot: PreviewSlot }
  | { kind: "confirm" }
  | { kind: "off" }
  | { kind: "failed"; message: string };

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

export function serverText(server: { label: string; port: number }): string {
  return `${server.label} · ${server.port}`;
}

export function stoppedText(slot: PreviewSlot): string {
  return `${slot.label} · ${slot.upstream_port} stopped`;
}

export function addressText(view: PreviewView): string {
  switch (view.kind) {
    case "open":
      return `localhost:${view.slot.upstream_port}${view.path}`;
    case "opening":
    case "confirm":
      return `localhost:${view.port}`;
    default:
      return "";
  }
}
