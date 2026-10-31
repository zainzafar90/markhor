import { readExact, readUuid } from "../contract-reader.ts";

export const MOVE_DIRECTIONS = ["from", "to"] as const;

export type MoveDirection = (typeof MOVE_DIRECTIONS)[number];

export const MOVE_STAGES = ["moving", "moved"] as const;

export type MoveStage = (typeof MOVE_STAGES)[number];

/* set while moving, once moved away, and on a chat that arrived by a move */
export type ChatMove = {
  transfer_id: string;
  direction: MoveDirection;
  stage: MoveStage;
  /* the other machine's display name */
  machine: string;
  other_conversation_id: string | null;
};

export function readChatMove(value: unknown, path: string): ChatMove {
  const link = readExact(value, path, [
    "transfer_id",
    "direction",
    "stage",
    "machine",
    "other_conversation_id",
  ]);

  return {
    transfer_id: readUuid(link, "transfer_id"),
    direction: link.oneOf("direction", MOVE_DIRECTIONS),
    stage: link.oneOf("stage", MOVE_STAGES),
    machine: link.str("machine"),
    other_conversation_id:
      link.raw("other_conversation_id") === null ? null : readUuid(link, "other_conversation_id"),
  };
}
