import { ICON_EMOJI_MAX_CHARS, type IconChoice } from "./project-icon-contract.ts";

const PLAIN = /[\p{L}\p{N}\s\p{Cc}]/u;

/* null: fine to send */
export function emojiProblem(text: string): string | null {
  const emoji = text.trim();

  if (emoji === "" || [...emoji].length > ICON_EMOJI_MAX_CHARS || PLAIN.test(emoji)) {
    return "Use a single emoji.";
  }

  return null;
}

/* null: fine to send */
export function pathProblem(text: string): string | null {
  const path = text.trim();

  if (path === "" || path.startsWith("/") || path.split("/").includes("..")) {
    return "Use a path inside the project, like public/logo.png.";
  }

  return null;
}

export type IconDraft = { emoji: string; path: string };

export function draftOf(icon: IconChoice | undefined): IconDraft {
  return {
    emoji: icon?.kind === "emoji" ? icon.emoji : "",
    path: icon?.kind === "file" ? icon.path : "",
  };
}

/* the emoji wins when both are filled */
export function choiceOf(draft: IconDraft): IconChoice | null {
  if (draft.emoji.trim() !== "") {
    return { kind: "emoji", emoji: draft.emoji.trim() };
  }

  return draft.path.trim() === "" ? null : { kind: "file", path: draft.path.trim() };
}
