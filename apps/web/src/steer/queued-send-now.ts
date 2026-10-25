import type { SteerGate } from "./steer-gate.ts";

export type SendNow = { kind: "ready"; runId: string } | { kind: "off"; reason: string };

export type SendNowKey = {
  key: string;
  meta: boolean;
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  composing: boolean;
};

export const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

export const NOTHING_RUNNING =
  "Nothing is running. This message starts on its own when it is next.";

export function sendNowHint(isMac: boolean): string {
  return isMac ? "⌘↵" : "Ctrl+Enter";
}

/* Mod+Enter, as in the composer */
export function isSendNowKey(input: SendNowKey): boolean {
  if (input.composing || input.key !== "Enter" || input.shift || input.alt) {
    return false;
  }

  return input.meta || input.ctrl;
}

export function isSendNowEvent(event: {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  nativeEvent: { isComposing: boolean };
}): boolean {
  return isSendNowKey({
    key: event.key,
    meta: event.metaKey,
    ctrl: event.ctrlKey,
    shift: event.shiftKey,
    alt: event.altKey,
    composing: event.nativeEvent.isComposing,
  });
}

/* never hidden: a queued row always says why */
export function sendNowState(gate: SteerGate): SendNow {
  switch (gate.kind) {
    case "ready": {
      return { kind: "ready", runId: gate.runId };
    }
    case "off": {
      return { kind: "off", reason: gate.reason };
    }
    case "hidden": {
      return { kind: "off", reason: gate.reason ?? NOTHING_RUNNING };
    }
  }
}
