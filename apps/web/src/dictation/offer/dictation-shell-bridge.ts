import { shellPart } from "../../shell/shell-bridge.ts";

/* what the desktop app's page bridge offers */
export type ShellDictation = {
  start(language: string | null): Promise<number>;
  stop(): Promise<void>;
  cancel(): Promise<void>;
  languages(): Promise<string[]>;
  openSettings(): Promise<void>;
  subscribe(listener: (event: unknown) => void): () => void;
};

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
