import { readFileSync } from "node:fs";

import type { Block } from "../../contract/run/block-contract.ts";

export const FIXTURES: URL = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

export function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

export function withoutOrdinal(block: Block | undefined): Omit<Block, "ordinal"> | undefined {
  if (!block) {
    return undefined;
  }

  const { ordinal: _ordinal, ...rest } = block;
  return rest;
}
