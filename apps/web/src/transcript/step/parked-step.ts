import type { Block } from "../../contract/run/block-contract.ts";

export type ParkedStep = { name: string; detail: string | null };

export type ParkedKind = "command" | "read" | "edit" | "other";

/* server text: "Used <Name>[: <detail>]" */
const PARKED_LINE = /^Used (\w+)(?:: (.*))?$/s;

/* null keeps the line as an ordinary notice */
export function parkedStepOf(block: Block | undefined): ParkedStep | null {
  if (block?.kind !== "notice" || !block.block_id.startsWith("wake:")) {
    return null;
  }

  const match = PARKED_LINE.exec(block.text);
  const name = match?.[1];

  return name === undefined ? null : { name, detail: match?.[2] ?? null };
}

export function parkedKind(name: string): ParkedKind {
  switch (name.toLowerCase()) {
    case "bash": {
      return "command";
    }
    case "read": {
      return "read";
    }
    case "edit":
    case "write": {
      return "edit";
    }
    default: {
      return "other";
    }
  }
}
