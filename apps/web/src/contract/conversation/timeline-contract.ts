import { readOptionalFlag } from "../workspace/attachment-contract.ts";
import { readExact, readUuid } from "../contract-reader.ts";

/* ordinal: the group's first user message; bookmarked: any turn in it */
export type TurnGroup = { ordinal: number; turns: number; bookmarked?: boolean };

export type TimelineTurns = {
  environment_id: string;
  turns: number;
  last_ordinal: number;
  groups: TurnGroup[];
};

export type TurnPreview = {
  environment_id: string;
  ordinal: number;
  prompt: string;
  reply: string | null;
};

function readGroup(value: unknown, path: string): TurnGroup {
  const group = readExact(value, path, ["ordinal", "turns"], ["bookmarked"]);

  return {
    ordinal: group.uint("ordinal"),
    turns: group.uint("turns"),
    ...(readOptionalFlag(group, "bookmarked") && { bookmarked: true }),
  };
}

export function readTimelineTurns(value: unknown): TimelineTurns {
  const turns = readExact(value, "turns", ["environment_id", "turns", "last_ordinal", "groups"]);

  return {
    environment_id: readUuid(turns, "environment_id"),
    turns: turns.uint("turns"),
    last_ordinal: turns.uint("last_ordinal"),
    groups: turns.list("groups").map((item, index) => readGroup(item, `turns.groups[${index}]`)),
  };
}

export function readTurnPreview(value: unknown): TurnPreview {
  const preview = readExact(value, "preview", ["environment_id", "ordinal", "prompt", "reply"]);

  return {
    environment_id: readUuid(preview, "environment_id"),
    ordinal: preview.uint("ordinal"),
    prompt: preview.str("prompt"),
    reply: preview.nullableStr("reply"),
  };
}
