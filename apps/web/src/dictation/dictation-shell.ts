import {
  readFailure,
  type Failure,
  type Recognizer,
  type RecognizerEvent,
  type TakeHandle,
} from "./dictation-recognizer.ts";

/* what the desktop app's page bridge offers */
export type ShellDictation = {
  start(language: string | null): Promise<void>;
  stop(): Promise<void>;
  cancel(): Promise<void>;
  languages(): Promise<string[]>;
  openSettings(): Promise<void>;
  subscribe(listener: (event: unknown) => void): () => void;
};

const METHODS = ["start", "stop", "cancel", "languages", "openSettings", "subscribe"] as const;

function isShellDictation(value: unknown): value is ShellDictation {
  return (
    typeof value === "object" &&
    value !== null &&
    METHODS.every((name) => typeof Reflect.get(value, name) === "function")
  );
}

/* null in a browser: only the desktop app injects it */
export function shellDictation(): ShellDictation | null {
  const shell: unknown = Reflect.get(window, "__zenroShell");
  const dictation: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, "dictation") : undefined;

  return isShellDictation(dictation) ? dictation : null;
}

function unreadable(raw: unknown): RecognizerEvent {
  console.warn("zenro: unreadable dictation message", raw);
  return {
    kind: "failed",
    failure: { reason: "unavailable", message: "Dictation sent a message Zenro could not read" },
  };
}

export function parseShellEvent(raw: unknown): RecognizerEvent {
  if (typeof raw !== "object" || raw === null) {
    return unreadable(raw);
  }

  const kind: unknown = Reflect.get(raw, "kind");
  const text: unknown = Reflect.get(raw, "text");
  const level: unknown = Reflect.get(raw, "level");

  if (kind === "listening") {
    return { kind };
  }

  if (kind === "level" && typeof level === "number") {
    return { kind, level };
  }

  if ((kind === "partial" || kind === "final") && typeof text === "string") {
    return { kind, text };
  }

  if (kind === "failed") {
    return { kind, failure: readFailure(raw) };
  }

  return unreadable(raw);
}

function failed(failure: Failure): RecognizerEvent {
  return { kind: "failed", failure };
}

/* macOS on-device recognition through the app */
export function shellRecognizer(shell: ShellDictation): Recognizer {
  return {
    kind: "desktop",
    levels: true,
    start(options, emit): TakeHandle {
      let ended = false;
      const finish = (): void => {
        ended = true;
        unsubscribe();
      };
      const report = (error: unknown): void => {
        finish();
        emit(failed(readFailure(error)));
      };
      const unsubscribe = shell.subscribe((raw) => {
        if (ended) {
          return;
        }

        const event = parseShellEvent(raw);

        if (event.kind === "final" || event.kind === "failed") {
          finish();
        }

        emit(event);
      });

      shell.start(options.language).catch(report);

      return {
        stop() {
          if (!ended) {
            shell.stop().catch(report);
          }
        },
        cancel() {
          if (!ended) {
            finish();
            shell
              .cancel()
              .catch((error: unknown) => console.warn("zenro: dictation cancel", error));
          }
        },
      };
    },
  };
}
