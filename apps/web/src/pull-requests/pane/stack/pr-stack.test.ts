import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrList } from "../../../contract/git/pull-request-list-contract.ts";
import type { PrStack } from "../../../contract/git/stack/pull-request-stack-contract.ts";
import type { PrListLoad } from "../pr-queries.ts";
import { stackFor } from "./pr-stack.ts";

const chain = (...numbers: number[]): PrStack => ({
  items: numbers.map((number) => ({ number, title: `PR ${number}`, state: "open" as const })),
});

const page = (...stacks: PrStack[]): PrListLoad => ({
  kind: "ok",
  list: { stacks } as unknown as PrList,
});

test("a pull request outside every stack has none", () => {
  assert.equal(stackFor([page(chain(1, 2))], 5), null);
});

test("the longest stack across pages wins", () => {
  const found = stackFor([page(chain(1, 2)), page(chain(1, 2, 3))], 2);

  assert.deepEqual(
    found?.items.map((item) => item.number),
    [1, 2, 3],
  );
});

test("a failed page adds no stack", () => {
  const failed = { kind: "failed" } as unknown as PrListLoad;

  assert.equal(stackFor([failed], 1), null);
});
