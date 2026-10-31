import { readFileSync } from "node:fs";

import { readBlockPage, type BlockPage } from "../contract/run/block-contract.ts";
import {
  createSnapshotCache,
  snapshotScope,
  type SnapshotMeta,
  type SnapshotPort,
} from "./snapshot-cache.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
export const page = readBlockPage(
  JSON.parse(readFileSync(new URL("block-page.json", FIXTURES), "utf8")),
);

export type FakePort = SnapshotPort & {
  pages: Map<string, unknown>;
  meta: Map<string, SnapshotMeta>;
};

export function fakePort(): FakePort {
  const pages = new Map<string, unknown>();
  const meta = new Map<string, SnapshotMeta>();

  return {
    pages,
    meta,
    readPage: async (key) => structuredClone(pages.get(key)),
    readMeta: async () => [...meta.values()],
    async write(entry, value) {
      pages.set(entry.key, structuredClone(value));
      meta.set(entry.key, entry);
    },
    async remove(keys) {
      keys.forEach((key) => {
        pages.delete(key);
        meta.delete(key);
      });
    },
    async clear() {
      pages.clear();
      meta.clear();
    },
  };
}

export const ORIGIN = "http://127.0.0.1:7420";

export function cacheFor(
  port: SnapshotPort | null,
  token: { value: string | null },
  origin = ORIGIN,
) {
  let clock = 0;

  return createSnapshotCache({
    port: Promise.resolve(port),
    origin,
    now: () => (clock += 1),
    scope: () => (token.value === null ? null : snapshotScope(origin, token.value)),
  });
}

export function withGeneration(generation: number): BlockPage {
  return { ...page, journal_generation: generation };
}
