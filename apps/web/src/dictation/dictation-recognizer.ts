const FAILURE_REASONS = [
  "denied",
  "busy",
  "unsupported-language",
  "no-speech",
  "unavailable",
] as const;

export type FailureReason = (typeof FAILURE_REASONS)[number];

export type Failure = { reason: FailureReason; message: string };

export type RecognizerEvent =
  | { kind: "listening" }
  | { kind: "level"; level: number }
  | { kind: "partial"; text: string }
  | { kind: "final"; text: string }
  | { kind: "failed"; failure: Failure };

export type TakeHandle = {
  /* the final result still arrives */
  stop(): void;
  /* nothing more arrives */
  cancel(): Promise<boolean>;
  /* settles at the browser's end; absent: closed by final or failed */
  closed?: Promise<void>;
};

export type RecognizerKind = "desktop" | "browser" | "mock";

export type Recognizer = {
  kind: RecognizerKind;
  /* false: no level meter to show */
  levels: boolean;
  /* null language: the system's own */
  start(options: { language: string | null }, emit: (event: RecognizerEvent) => void): TakeHandle;
};

export function isFailureReason(value: unknown): value is FailureReason {
  return FAILURE_REASONS.some((reason) => reason === value);
}

/* shell and thrown errors share this shape */
export function readFailure(value: unknown): Failure {
  if (typeof value === "object" && value !== null) {
    const reason: unknown = Reflect.get(value, "reason");
    const message: unknown = Reflect.get(value, "message");

    if (isFailureReason(reason) && typeof message === "string") {
      return { reason, message };
    }
  }

  const text = value instanceof Error ? value.message : value;

  return {
    reason: "unavailable",
    message: typeof text === "string" && text !== "" ? text : "Dictation failed",
  };
}
