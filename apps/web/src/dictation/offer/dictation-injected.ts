import type { Recognizer } from "../dictation-recognizer.ts";

/* mock mode puts a fake recognizer here */
let injected: Recognizer | null = null;

export function injectRecognizer(recognizer: Recognizer | null): void {
  injected = recognizer;
}

export function injectedRecognizer(): Recognizer | null {
  return injected;
}
