import { fail } from "../contract-reader.ts";

export const HARNESSES = ["claude", "codex", "opencode", "pi", "cursor", "acp", "fake"] as const;

export type Harness = (typeof HARNESSES)[number];

export function readHarness(value: unknown, path: string): Harness {
  const found = HARNESSES.find((candidate) => candidate === value);

  return found ?? fail(path, `expected one of ${HARNESSES.join(", ")}`);
}
