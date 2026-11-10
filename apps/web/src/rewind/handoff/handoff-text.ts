import type { Block } from "../../contract/run/block-contract.ts";

export const HANDOFF_CAP = 12_000;

export const HANDOFF_HEAD = "Continuing from an earlier chat. The conversation so far:";

export const LEFT_OUT = "[Earlier messages left out]";

function lineOf(block: Block): string | null {
  if (block.rewound !== undefined) {
    return null;
  }

  if (block.kind !== "user_text" && block.kind !== "assistant_text") {
    return null;
  }

  const text = block.text.trim();

  if (text === "") {
    return null;
  }

  return `${block.kind === "user_text" ? "You" : "Agent"}: ${text}`;
}

function newestWithin(lines: readonly string[], cap: number): { kept: string[]; cut: boolean } {
  const kept: string[] = [];
  let used = 0;

  for (const line of lines.toReversed()) {
    const cost = line.length + 2;

    if (used + cost > cap) {
      if (kept.length === 0) {
        kept.push(`…${line.slice(-(cap - 1))}`);
      }

      return { kept: kept.toReversed(), cut: true };
    }

    kept.push(line);
    used += cost;
  }

  return { kept: kept.toReversed(), cut: false };
}

export function buildHandoffText(
  blocks: readonly Block[],
  olderUnloaded: boolean,
  cap: number = HANDOFF_CAP,
): string {
  const lines = blocks.flatMap((block) => lineOf(block) ?? []);
  const { kept, cut } = newestWithin(lines, cap);
  const leftOut = cut || olderUnloaded ? [LEFT_OUT] : [];

  return [HANDOFF_HEAD, ...leftOut, ...kept, ""].join("\n\n");
}
