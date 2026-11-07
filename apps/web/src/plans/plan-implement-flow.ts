import type { ChatSendResult } from "../composer/composer-send.ts";
import type { ImplementStep } from "./plan-implement-model.ts";

export type ImplementState = { waiting: boolean; error: string | null };

export type ImplementFlow = {
  subscribe(listener: () => void): () => void;
  snapshot(): ImplementState;
  start(): void;
  settle(step: ImplementStep, saveError: string | null): void;
};

const IDLE: ImplementState = { waiting: false, error: null };

/* send waits for plan off; one send per start */
export function createImplementFlow(send: () => ChatSendResult): ImplementFlow {
  let state = IDLE;
  const listeners = new Set<() => void>();

  function set(next: ImplementState): void {
    state = next;
    listeners.forEach((listener) => listener());
  }

  return {
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    snapshot: () => state,
    start() {
      set({ waiting: true, error: null });
    },
    settle(step, saveError) {
      if (!state.waiting || step === "wait") {
        return;
      }

      if (step === "failed") {
        set({ waiting: false, error: saveError });

        return;
      }

      const result = send();

      set({ waiting: false, error: result.kind === "failed" ? result.message : null });
    },
  };
}
