import { mkdir } from "node:fs/promises";
import { join } from "node:path";

import type { EngineBrowser } from "./bench-engine.ts";
import type { Group } from "./bench-groups.ts";
import type { Sizes } from "./bench-options.ts";
import { seedHistory, type Artifacts, type ZenroServer } from "./bench-server.ts";

/* history: S1–S6, S13, S14; preload: S7; typing: S11 */
export type SeedName = "history" | "preload" | "typing";

export type Seeded = { dir: string; ids: string[] };

export type GroupContext = {
  lanes: readonly EngineBrowser[];
  artifacts: Artifacts;
  sizes: Sizes;
  quick: boolean;
  seeds: ReadonlyMap<SeedName, Seeded>;
  /* unseeded; streams, S16 and S17 share it */
  live: ZenroServer;
};

const SEEDS_FOR: Record<Group, readonly SeedName[]> = {
  phase: ["history", "preload"],
  import: [],
  composer: ["typing"],
  input: [],
  layout: [],
  checkpoints: [],
  rewind: [],
  "project-search": [],
  "turn-diffs": [],
  "reply-comments": ["history", "typing"],
  "rich-replies": [],
  "file-tree": [],
  "file-editor": [],
  dictation: [],
  activity: [],
  git: [],
  prs: [],
  "pr-review": [],
  schedule: [],
  terminal: [],
  "fan-out": [],
  voice: [],
  agents: [],
  preview: [],
  mcp: [],
};

function sizeOf(name: SeedName, sizes: Sizes): { messages: number; chats: number } {
  switch (name) {
    case "history": {
      return { messages: sizes.messages, chats: 2 };
    }
    case "preload": {
      return { messages: sizes.preloadMessages, chats: sizes.preloadChats };
    }
    case "typing": {
      return { messages: sizes.composerMessages, chats: 1 };
    }
  }
}

/* seeding is not measured, so it runs at once */
export async function seedGroups(
  artifacts: Artifacts,
  root: string,
  groups: readonly Group[],
  sizes: Sizes,
): Promise<Map<SeedName, Seeded>> {
  const names = [...new Set(groups.flatMap((group) => SEEDS_FOR[group]))];
  const seeded = await Promise.all(
    names.map(async (name): Promise<[SeedName, Seeded]> => {
      const { messages, chats } = sizeOf(name, sizes);
      const dir = join(root, name);

      console.log(`bench: seeding ${chats} chats x ${messages} messages (${name})`);
      await mkdir(dir);

      return [name, { dir, ids: await seedHistory(artifacts, dir, messages, chats) }];
    }),
  );

  return new Map(seeded);
}

export function seedOf(context: GroupContext, name: SeedName): Seeded {
  const seeded = context.seeds.get(name);

  if (seeded === undefined) {
    throw new Error(`the ${name} chats were not seeded`);
  }

  return seeded;
}
