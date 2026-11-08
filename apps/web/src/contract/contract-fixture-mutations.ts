import assert from "node:assert/strict";

import { isRecord } from "./contract-reader.ts";

/* yields every nested object of a cloned tree */
function* objectNodes(value: unknown): Generator<Record<string, unknown>> {
  if (Array.isArray(value)) {
    for (const item of value) {
      yield* objectNodes(item);
    }
  }

  if (isRecord(value)) {
    yield value;

    for (const item of Object.values(value)) {
      yield* objectNodes(item);
    }
  }
}

export function mutations(
  fixture: unknown,
  optional: readonly string[],
): Array<{ label: string; value: unknown; unknown: boolean }> {
  const count = [...objectNodes(fixture)].length;
  const result: Array<{ label: string; value: unknown; unknown: boolean }> = [];

  for (let index = 0; index < count; index += 1) {
    const extra = structuredClone(fixture);
    const node = [...objectNodes(extra)][index];
    assert.ok(node);
    node["zz_unknown"] = 1;
    result.push({ label: `unknown field in node ${index}`, value: extra, unknown: true });

    const required = Object.keys(node).filter(
      (name) => name !== "zz_unknown" && !optional.includes(name),
    );

    for (const key of required) {
      const missing = structuredClone(fixture);
      const target = [...objectNodes(missing)][index];
      assert.ok(target);
      delete target[key];
      result.push({
        label: `missing "${key}" in node ${index}`,
        value: missing,
        unknown: false,
      });
    }
  }

  return result;
}
