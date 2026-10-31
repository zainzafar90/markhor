import type { ErrorCode, ErrorReply } from "../contract/conversation/reply-contract.ts";

/* codes whose server message is internal wording; persistence_failed's is not */
const FIXED: Partial<Record<ErrorCode, string>> = {
  command_id_conflict: "That request was already used. Try again.",
  conversation_id_conflict: "That chat id is already taken. Try again.",
  environment_mismatch: "That belongs to a different server.",
};

const FALLBACK = "That didn't work. Try again.";

export function upperFirst(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function sentence(text: string): string {
  const trimmed = text.trim();

  if (trimmed === "") {
    return FALLBACK;
  }

  const capital = upperFirst(trimmed);

  return /[.!?]$/.test(capital) ? capital : `${capital}.`;
}

export function describeError(error: ErrorReply): string {
  return FIXED[error.error] ?? sentence(error.message);
}
