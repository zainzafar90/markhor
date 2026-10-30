import type { ErrorCode, ErrorReply } from "../contract/reply-contract.ts";

/* codes whose server message is internal wording */
const FIXED: Partial<Record<ErrorCode, string>> = {
  unauthorized: "You're signed out of this server. Sign in again.",
  rate_limited: "Too many requests. Wait a moment and try again.",
  persistence_failed: "The server couldn't save that. Try again.",
  command_id_conflict: "That request was already used. Try again.",
  conversation_id_conflict: "That chat id is already taken. Try again.",
  environment_mismatch: "That belongs to a different server.",
  unsupported: "This server doesn't support that.",
};

const FALLBACK = "That didn't work. Try again.";

function sentence(text: string): string {
  const trimmed = text.trim();

  if (trimmed === "") {
    return FALLBACK;
  }

  const capital = trimmed.charAt(0).toUpperCase() + trimmed.slice(1);

  return /[.!?]$/.test(capital) ? capital : `${capital}.`;
}

export function describeError(error: ErrorReply): string {
  return FIXED[error.error] ?? sentence(error.message);
}
