/* an edit typed into a queued row, kept outside the row: another tab can unmount the row */
export type HeldEdit =
  | { kind: "unsent"; text: string }
  | { kind: "sending"; text: string }
  | { kind: "refused"; text: string; message: string };

export type SendNowOutcome = { ok: true } | { ok: false; message: string };

export type SendNowHold = {
  read(commandId: string): HeldEdit | undefined;
  subscribe(listener: () => void): () => void;
  /* the row's open edit box; null: closed or saved */
  track(commandId: string, edit: string | null): void;
  sending(commandId: string, text: string): void;
  settle(commandId: string, text: string, outcome: SendNowOutcome): void;
  dismiss(commandId: string): void;
};

export function createSendNowHold(): SendNowHold {
  const held = new Map<string, HeldEdit>();
  const listeners = new Set<() => void>();

  function put(commandId: string, next: HeldEdit | undefined): void {
    if (next === undefined) {
      held.delete(commandId);
    } else {
      held.set(commandId, next);
    }

    for (const listener of listeners) {
      listener();
    }
  }

  return {
    read: (commandId) => held.get(commandId),
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    track(commandId, edit) {
      const current = held.get(commandId);

      /* a send in flight or a refusal is not the box's to change */
      if (current !== undefined && current.kind !== "unsent") {
        return;
      }

      if (current?.text === edit) {
        return;
      }

      put(commandId, edit === null ? undefined : { kind: "unsent", text: edit });
    },
    sending: (commandId, text) => put(commandId, { kind: "sending", text }),
    settle(commandId, text, outcome) {
      put(commandId, outcome.ok ? undefined : { kind: "refused", text, message: outcome.message });
    },
    dismiss: (commandId) => put(commandId, undefined),
  };
}

export const sendNowHold = createSendNowHold();
