import { turnCount } from "./rewind-choices.ts";

export type RewindCopy = {
  title: string;
  summary(turns: number): string;
  chatOnly: string;
  chatAndFiles: string;
  working: string;
};

export const REWIND_COPY: RewindCopy = {
  title: "Rewind to here",
  summary: (turns) =>
    `${turnCount(turns)} will fold away. The agent goes on from the chat as it was before this message, and the message comes back in the composer.`,
  chatOnly: "Rewind chat only",
  chatAndFiles: "Rewind chat and files",
  working: "Rewinding…",
};

/* retry and edit are a rewind, then a send */
export function resendCopy(title: string): RewindCopy {
  return {
    title,
    summary: (turns) =>
      turns === 1
        ? "This turn folds away, then the message is sent."
        : `This hides the ${turnCount(turns - 1)} after it, then the message is sent.`,
    chatOnly: "Keep current files and send",
    chatAndFiles: "Restore files and send",
    working: "Rewinding and sending…",
  };
}
