import type { ChatMove } from "../contract/transfer/transfer-link-contract.ts";

export type ChatMoveNote =
  | { kind: "moving"; machine: string; transferId: string }
  | { kind: "moved-away"; machine: string; otherId: string | null }
  | { kind: "moved-here"; machine: string };

/* what the chat's link says about it; null: an ordinary chat */
export function chatMoveNote(link: ChatMove | undefined): ChatMoveNote | null {
  if (link === undefined) {
    return null;
  }

  if (link.direction === "from") {
    return { kind: "moved-here", machine: link.machine };
  }

  return link.stage === "moving"
    ? { kind: "moving", machine: link.machine, transferId: link.transfer_id }
    : { kind: "moved-away", machine: link.machine, otherId: link.other_conversation_id };
}

/* the server refuses these sends too; the composer says why first */
export function moveSendRefusal(summary: { chat_move?: ChatMove } | null): string | null {
  const note = chatMoveNote(summary?.chat_move);

  if (note?.kind === "moving") {
    return `Moving to ${note.machine}. Sends wait until the move is done.`;
  }

  return note?.kind === "moved-away"
    ? `This chat moved to ${note.machine}. Continue in the new chat.`
    : null;
}
