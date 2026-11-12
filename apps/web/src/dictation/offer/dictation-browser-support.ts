type Alternative = { transcript: string };

export type ResultList = ArrayLike<ArrayLike<Alternative> & { isFinal: boolean }>;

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

export type Make = () => BrowserRecognition;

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
