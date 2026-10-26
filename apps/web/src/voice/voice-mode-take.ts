import type {
  Failure,
  Recognizer,
  RecognizerEvent,
  TakeHandle,
} from "../dictation/dictation-recognizer.ts";
import {
  sameSnapshot,
  snapshotOf,
  STOP_GRACE_MS,
  TICK_MS,
  type Snapshot,
} from "../dictation/dictation-take.ts";
import { listenVerdict } from "./voice-mode-rules.ts";
import type { Clock } from "./voice-mode-types.ts";

export type TakeDeps = Clock & {
  recognizer: Recognizer;
  language: string | null;
  silenceMs: number;
};

export type TakeHooks = {
  /* the mic is open; once per take */
  listening(): void;
  /* end of speech reached; waiting for the final words */
  finishing(): void;
  frame(shown: Snapshot): void;
  /* a clear end of speech; text may be empty */
  settled(text: string): void;
  /* the engine stopped before an end of speech */
  early(text: string): void;
  timeout(kind: "idle" | "cap", text: string): void;
  failed(failure: Failure, text: string): void;
};

export type Take = {
  /* ends speech now and waits for the final words */
  finish(): void;
  /* nothing more arrives */
  cancel(): void;
};

const START_FAILED: Failure = {
  reason: "unavailable",
  message: "Voice mode could not open the microphone",
};

/* one utterance: mic open to a clear end of speech */
export function openTake(deps: TakeDeps, hooks: TakeHooks): Take {
  let closed = false;
  let stopping = false;
  let handle: TakeHandle | null = null;
  let listeningAt: number | null = null;
  let partial = "";
  let level = 0;
  let lastTextAt: number | null = null;
  let shown: Snapshot | null = null;
  let stopTick: (() => void) | null = null;
  let stopGrace: (() => void) | null = null;

  function close(): void {
    closed = true;
    stopTick?.();
    stopGrace?.();
    stopTick = null;
    stopGrace = null;
  }

  function cancel(): void {
    if (!closed) {
      close();
      handle?.cancel();
    }
  }

  function settle(text: string): void {
    close();
    hooks.settled(text);
  }

  function draw(at: number): void {
    const next = snapshotOf({ elapsedMs: at - (listeningAt ?? at), level, partial });

    if (shown === null || !sameSnapshot(shown, next)) {
      shown = next;
      hooks.frame(next);
    }
  }

  function finish(): void {
    if (closed || stopping || listeningAt === null) {
      return;
    }

    stopping = true;
    hooks.finishing();
    stopTick?.();
    stopTick = null;
    stopGrace = deps.later(() => {
      handle?.cancel();
      settle(partial);
    }, STOP_GRACE_MS);
    handle?.stop();
  }

  function tick(): void {
    if (closed || stopping || listeningAt === null) {
      return;
    }

    const at = deps.now();
    const verdict = listenVerdict({
      elapsedMs: at - listeningAt,
      quietMs: at - (lastTextAt ?? listeningAt),
      heard: partial.trim() !== "",
      silenceMs: deps.silenceMs,
    });

    if (verdict === "continue") {
      draw(at);
    } else if (verdict === "end-of-speech") {
      finish();
    } else {
      const text = partial;

      cancel();
      hooks.timeout(verdict, text);
    }
  }

  function begin(): void {
    try {
      handle = deps.recognizer.start({ language: deps.language }, onEvent);
    } catch (error) {
      console.warn("zenro: voice mode did not start the microphone", error);
      close();
      hooks.failed(START_FAILED, partial);
    }
  }

  function engineEnded(finalText: string): void {
    const text = finalText.trim() === "" ? partial : finalText;

    if (stopping) {
      settle(text);
    } else {
      const quiet = deps.now() - (lastTextAt ?? deps.now());

      close();

      if (text.trim() !== "" && quiet >= deps.silenceMs) {
        hooks.settled(text);
      } else {
        hooks.early(text);
      }
    }
  }

  function onEvent(event: RecognizerEvent): void {
    if (closed) {
      return;
    }

    switch (event.kind) {
      case "listening": {
        if (listeningAt === null) {
          listeningAt = deps.now();
          stopTick = deps.every(tick, TICK_MS);
          hooks.listening();
          draw(listeningAt);
        }
        return;
      }
      case "level": {
        level = event.level;
        return;
      }
      case "partial": {
        if (event.text !== partial) {
          partial = event.text;
          lastTextAt = event.text.trim() === "" ? lastTextAt : deps.now();
        }
        return;
      }
      case "final": {
        engineEnded(event.text);
        return;
      }
      case "failed": {
        close();
        hooks.failed(event.failure, partial);
      }
    }
  }

  begin();

  return { finish, cancel };
}
