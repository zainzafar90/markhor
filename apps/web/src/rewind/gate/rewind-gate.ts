import type { RewindChoices } from "../rewind-choices.ts";
import { CANNOT_REWIND } from "./fork-gate.ts";

export function capChoicesForAgent(choices: RewindChoices, agentForks: boolean): RewindChoices {
  if (agentForks) {
    return choices;
  }

  const off = { enabled: false, reason: CANNOT_REWIND } as const;

  return {
    ...choices,
    chatOnly: off,
    chatAndFiles: off,
    filesOnly: choices.filesOnly ?? choices.chatAndFiles,
  };
}
