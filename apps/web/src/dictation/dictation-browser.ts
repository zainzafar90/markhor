import type {
  FailureReason,
  Recognizer,
  RecognizerEvent,
  TakeHandle,
} from "./dictation-recognizer.ts";
import { STOP_GRACE_MS } from "./dictation-take.ts";

type Alternative = { transcript: string };

type ResultList = ArrayLike<ArrayLike<Alternative> & { isFinal: boolean }>;

/* browser events carry type, results or error */
export type RecognitionEvent =
  | { type: "start" }
  | { type: "result"; results: ResultList }
  | { type: "error"; error: string }
  | { type: "end" };

/* the web speech api subset markhor uses */
export type BrowserRecognition = {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  addEventListener(
    type: RecognitionEvent["type"],
    listener: (event: RecognitionEvent) => void,
  ): void;
  start(): void;
  stop(): void;
  abort(): void;
};

type Make = () => BrowserRecognition;

const EVENT_TYPES: readonly RecognitionEvent["type"][] = ["start", "result", "error", "end"];

const ERROR_REASON: Record<string, FailureReason> = {
  "not-allowed": "denied",
  "service-not-allowed": "denied",
  "audio-capture": "busy",
  "language-not-supported": "unsupported-language",
  "no-speech": "no-speech",
};

const ERROR_TEXT: Record<FailureReason, string> = {
  denied: "Allow the microphone for this site in your browser's settings",
  busy: "Microphone is busy",
  "unsupported-language": "The browser cannot recognise that language",
  "no-speech": "No speech heard",
  unavailable: "The browser's speech service could not be reached",
};

function noop(): void {}

function transcript(results: ResultList): string {
  return Array.from(results, (result) => result[0]?.transcript ?? "").join("");
}

function isConstructor(value: unknown): value is new () => BrowserRecognition {
  return typeof value === "function";
}

/* null: this browser has no speech API */
export function browserMaker(): Make | null {
  const standard: unknown = Reflect.get(window, "SpeechRecognition");
  const prefixed: unknown = Reflect.get(window, "webkitSpeechRecognition");
  const Ctor = [standard, prefixed].find(isConstructor);

  return Ctor === undefined ? null : () => new Ctor();
}

/* audio goes to the browser's service only */
export function browserRecognizer(make: Make): Recognizer {
  return {
    kind: "browser",
    levels: false,
    start(options, emit): TakeHandle {
      const recognition = make();
      let heard = "";
      let ended = false;
      let finishCancel: ((closed: boolean) => void) | null = null;
      let closing: Promise<boolean> | null = null;
      let markClosed = noop;
      const whenClosed = new Promise<void>((resolve) => (markClosed = resolve));
      const send = (event: RecognizerEvent): void => {
        if (!ended) {
          emit(event);
        }
      };
      const fail = (reason: FailureReason): void => {
        send({ kind: "failed", failure: { reason, message: ERROR_TEXT[reason] } });
        ended = true;
      };
      const onEvent = (event: RecognitionEvent): void => {
        switch (event.type) {
          case "start": {
            send({ kind: "listening" });
            return;
          }
          case "result": {
            heard = transcript(event.results);
            send({ kind: "partial", text: heard });
            return;
          }
          case "error": {
            if (event.error !== "aborted") {
              fail(ERROR_REASON[event.error] ?? "unavailable");
            }
            return;
          }
          case "end": {
            markClosed();
            finishCancel?.(true);
            send({ kind: "final", text: heard });
            ended = true;
          }
        }
      };

      recognition.lang = options.language ?? navigator.language;
      recognition.continuous = true;
      recognition.interimResults = true;

      for (const type of EVENT_TYPES) {
        recognition.addEventListener(type, onEvent);
      }

      recognition.start();

      return {
        closed: whenClosed,
        stop: () => recognition.stop(),
        cancel() {
          if (ended) {
            return closing ?? Promise.resolve(true);
          }

          ended = true;
          closing = new Promise<boolean>((resolve) => {
            const timer = setTimeout(() => finishCancel?.(false), STOP_GRACE_MS);

            finishCancel = (closed) => {
              clearTimeout(timer);
              finishCancel = null;
              resolve(closed);
            };
          });

          try {
            recognition.abort();
          } catch (error) {
            console.warn("markhor: browser dictation cancel", error);
            markClosed();
            finishCancel?.(false);
          }

          return closing;
        },
      };
    },
  };
}
