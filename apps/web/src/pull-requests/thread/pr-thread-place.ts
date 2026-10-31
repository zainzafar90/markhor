import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PatchLine } from "../../git/diff-patch.ts";

export type TopThread = { thread: PrThread; why: "outdated" | "not_shown" };

export type PlacedThreads = {
  inline: Map<number, PrThread[]>;
  top: TopThread[];
};

function lineIndex(lines: readonly PatchLine[], thread: PrThread): number {
  if (thread.line === null) {
    return -1;
  }

  return lines.findIndex((line) => {
    if (thread.side === "right") {
      return line.kind !== "del" && line.newNo === thread.line;
    }

    return line.kind !== "add" && line.oldNo === thread.line;
  });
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
