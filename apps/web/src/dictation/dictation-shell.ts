import { shellPart } from "../shell/shell-bridge.ts";
import {
  readFailure,
  type Failure,
  type Recognizer,
  type RecognizerEvent,
  type TakeHandle,
} from "./dictation-recognizer.ts";

/* what the desktop app's page bridge offers */
export type ShellDictation = {
  start(language: string | null): Promise<number>;
  stop(): Promise<void>;
  cancel(): Promise<void>;
  languages(): Promise<string[]>;
  openSettings(): Promise<void>;
  subscribe(listener: (event: unknown) => void): () => void;
};

const closingTakes = new WeakMap<ShellDictation, Promise<boolean>>();

async function cancelShell(shell: ShellDictation): Promise<boolean> {
  try {
    await shell.cancel();
    return true;
  } catch (error) {
    console.warn("markhor: dictation cancel", error);
    return false;
  }
}

export function shellDictation(): ShellDictation | null {
  return shellPart<ShellDictation>("dictation", [
    "start",
    "stop",
    "cancel",
    "languages",
    "openSettings",
    "subscribe",
  ]);
}

function unreadable(raw: unknown): RecognizerEvent {
  console.warn("markhor: unreadable dictation message", raw);
  return {
    kind: "failed",
    failure: { reason: "unavailable", message: "Dictation sent a message Markhor could not read" },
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

function takeOf(raw: unknown): unknown {
  return typeof raw === "object" && raw !== null ? Reflect.get(raw, "take") : undefined;
}

function failed(failure: Failure): RecognizerEvent {
  return { kind: "failed", failure };
}

/* macos on-device recognition through the app */
export function shellRecognizer(shell: ShellDictation): Recognizer {
  return {
    kind: "desktop",
    levels: true,
    start(options, emit): TakeHandle {
      let ended = false;
      let launched = false;
      let closing: Promise<boolean> | null = null;
      let unsubscribe: (() => void) | null = null;
      /* the take the shell answered with; older takes' messages are not ours */
      let take: number | null = null;
      const early: unknown[] = [];
      const previous = closingTakes.get(shell);
      const finish = (): void => {
        ended = true;
        unsubscribe?.();
      };
      const report = (error: unknown): void => {
        finish();
        emit(failed(readFailure(error)));
      };
      const accept = (raw: unknown): void => {
        if (ended || takeOf(raw) !== take) {
          return;
        }

        const event = parseShellEvent(raw);

        if (event.kind === "final" || event.kind === "failed") {
          finish();
        }

        emit(event);
      };
      const onEvent = (raw: unknown): void => {
        if (take === null) {
          early.push(raw);
          return;
        }

        accept(raw);
      };

      const launch = (): Promise<void> => {
        if (ended) {
          return Promise.resolve();
        }

        launched = true;
        unsubscribe = shell.subscribe(onEvent);
        return shell.start(options.language).then((id) => {
          if (typeof id !== "number") {
            throw new Error("Dictation did not name its take");
          }

          take = id;
          early.splice(0).forEach(accept);
        });
      };
      const starting = previous
        ? previous.then((closed) => {
            if (!closed) {
              throw new Error("The previous microphone take could not close");
            }

            return launch();
          })
        : launch();

      starting.catch((error: unknown) => {
        if (!ended) {
          report(error);
        }
      });

      return {
        stop() {
          if (!ended) {
            shell.stop().catch(report);
          }
        },
        cancel() {
          if (ended) {
            return closing ?? Promise.resolve(true);
          }

          finish();

          if (!launched) {
            closing = previous ?? Promise.resolve(true);
            return closing;
          }

          closing = starting.then(
            () => cancelShell(shell),
            () => cancelShell(shell),
          );
          const pending = closing;

          closingTakes.set(shell, pending);
          pending.then(() => {
            if (closingTakes.get(shell) === pending) {
              closingTakes.delete(shell);
            }
          });
          return pending;
        },
      };
    },
  };
}
