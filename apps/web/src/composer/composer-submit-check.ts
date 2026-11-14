import { sendTooLong } from "../reply-comments/reply-comment-format.ts";

export const TOO_LONG = "Too long to send. Remove a comment or shorten the text.";

type QueueCheck = { kind: "ok" } | { kind: "skip" } | { kind: "error"; message: string };

/* run before any approval is declined */
export function checkQueue(canSend: boolean, text: string): QueueCheck {
  if (!canSend) {
    return { kind: "skip" };
  }

  return sendTooLong(text) ? { kind: "error", message: TOO_LONG } : { kind: "ok" };
}

export const UPLOADS_WAIT = "Send waits for the uploads to finish.";

export function waitingFor(uploading: boolean, chatGroupBlocked: string | null): string | null {
  return uploading ? UPLOADS_WAIT : chatGroupBlocked;
}
