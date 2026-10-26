import type { Synthesizer } from "./voice-synth-types.ts";

/* what the desktop app's page bridge offers for speaking */
export type ShellSpeech = {
  speak(text: string, rate: number): Promise<void>;
  pause(): Promise<void>;
  resume(): Promise<void>;
  stop(): Promise<void>;
  subscribe(listener: (event: unknown) => void): () => void;
};

const METHODS = ["speak", "pause", "resume", "stop", "subscribe"] as const;

function isShellSpeech(value: unknown): value is ShellSpeech {
  return (
    typeof value === "object" &&
    value !== null &&
    METHODS.every((name) => typeof Reflect.get(value, name) === "function")
  );
}

/* null in browsers; only the app injects it */
export function shellSpeech(): ShellSpeech | null {
  const shell: unknown = Reflect.get(window, "__zenroShell");
  const speech: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, "speech") : undefined;

  return isShellSpeech(speech) ? speech : null;
}

export type SpeechEvent = { kind: "ended" } | { kind: "failed"; message: string };

export function parseSpeechEvent(raw: unknown): SpeechEvent {
  if (typeof raw === "object" && raw !== null) {
    const kind: unknown = Reflect.get(raw, "kind");
    const message: unknown = Reflect.get(raw, "message");

    if (kind === "ended") {
      return { kind };
    }

    if (kind === "failed" && typeof message === "string") {
      return { kind, message };
    }
  }

  console.warn("zenro: unreadable speech message", raw);

  return { kind: "failed", message: "Speech sent a message Zenro could not read" };
}

function messageOf(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    const message: unknown = Reflect.get(error, "message");

    if (typeof message === "string" && message !== "") {
      return message;
    }
  }

  return "The app could not speak";
}

/* the macOS voice through the app; text never leaves the Mac */
export function shellSynthesizer(shell: ShellSpeech): Synthesizer {
  return {
    kind: "desktop",
    availability: () => ({ kind: "ready" }),
    subscribe: () => () => {},
    speak(text, rate, events) {
      let done = false;
      const finish = (): boolean => {
        const first = !done;

        done = true;
        unsubscribe();

        return first;
      };
      const unsubscribe = shell.subscribe((raw) => {
        const event = parseSpeechEvent(raw);

        if (!finish()) {
          return;
        }

        if (event.kind === "ended") {
          events.onEnd();
        } else {
          events.onError({ message: event.message });
        }
      });
      const report = (error: unknown): void => {
        if (finish()) {
          events.onError({ message: messageOf(error) });
        }
      };

      shell.speak(text, rate).catch(report);

      return {
        pause: () => void shell.pause().catch(report),
        resume: () => void shell.resume().catch(report),
        cancel() {
          if (finish()) {
            shell.stop().catch((error: unknown) => console.warn("zenro: speech stop", error));
          }
        },
      };
    },
  };
}
