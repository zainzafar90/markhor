import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createSignal } from "../store/transcript-signal.ts";

export type SteerRefusal = { commandId: string; reason: string };

export type SteerRefusals = {
  latest(): SteerRefusal | null;
  subscribe(listener: () => void): () => void;
  note(event: MarkhorEvent): void;
  clear(): void;
};

export function createSteerRefusals(): SteerRefusals {
  const signal = createSignal();
  let refusal: SteerRefusal | null = null;

  return {
    latest: () => refusal,
    subscribe: signal.subscribe,
    note(event) {
      if (event.type !== "command.requeued" || !event.command_id) {
        return;
      }

      /* a reason marks a refusal */
      const { reason } = event.data;

      if (reason === undefined) {
        return;
      }

      refusal = { commandId: event.command_id, reason };
      signal.emit();
    },
    clear() {
      if (refusal === null) {
        return;
      }

      refusal = null;
      signal.emit();
    },
  };
}
