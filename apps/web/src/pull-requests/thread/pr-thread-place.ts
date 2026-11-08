import type { PrSide, PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PatchLine } from "../../git/diff-patch.ts";

type TopThread = { thread: PrThread; why: "outdated" | "not_shown" };

type PlacedThreads = {
  inline: Map<number, PrThread[]>;
  top: TopThread[];
};

export function diffLineIndex(lines: readonly PatchLine[], at: number, side: PrSide): number {
  return lines.findIndex((line) => {
    if (side === "right") {
      return line.kind !== "del" && line.newNo === at;
    }

    return line.kind !== "add" && line.oldNo === at;
  });
}

function lineIndex(lines: readonly PatchLine[], thread: PrThread): number {
  if (thread.line === null) {
    return -1;
  }

  return diffLineIndex(lines, thread.line, thread.side);
}

export function placeThreads(
  lines: readonly PatchLine[],
  threads: readonly PrThread[],
): PlacedThreads {
  const inline = new Map<number, PrThread[]>();
  const top: TopThread[] = [];

  for (const thread of threads) {
    if (thread.outdated) {
      top.push({ thread, why: "outdated" });
      continue;
    }

    const index = lineIndex(lines, thread);

    if (index < 0) {
      top.push({ thread, why: "not_shown" });
      continue;
    }

    inline.set(index, [...(inline.get(index) ?? []), thread]);
  }

  return { inline, top };
}
