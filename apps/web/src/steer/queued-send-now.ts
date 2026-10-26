import { matchEventOf, type KeyInput } from "../composer/composer-keys.ts";
import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";
import type { SteerGate } from "./steer-gate.ts";

export type SendNow = { kind: "ready"; runId: string } | { kind: "off"; reason: string };

export type SendNowKey = KeyInput;

export const NOTHING_RUNNING =
  "Nothing is running. This message starts on its own when it is next.";

export function isSendNowKey(input: SendNowKey, bindings: Bindings): boolean {
  return !input.composing && matchesAction(matchEventOf(input), "composer.flip", bindings);
}

export function isSendNowEvent(
  event: {
    key: string;
    code: string;
    metaKey: boolean;
    ctrlKey: boolean;
    shiftKey: boolean;
    altKey: boolean;
    nativeEvent: { isComposing: boolean };
  },
  bindings: Bindings,
): boolean {
  return isSendNowKey(
    {
      key: event.key,
      code: event.code,
      meta: event.metaKey,
      ctrl: event.ctrlKey,
      shift: event.shiftKey,
      alt: event.altKey,
      composing: event.nativeEvent.isComposing,
    },
    bindings,
  );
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
