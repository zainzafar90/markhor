import { injectSynthesizer } from "../voice/voice-synth-source.ts";
import { mockSynthesizer, type SpokenLog } from "./mock-speech.ts";

/* the page reads what was spoken here; a test can check it */
export function installMockSpeech(): SpokenLog {
  const log: SpokenLog = [];

  injectSynthesizer(mockSynthesizer({ log }));
  Object.defineProperty(window, "__markhorMockSpeech", { value: log, configurable: true });

  return log;
}
