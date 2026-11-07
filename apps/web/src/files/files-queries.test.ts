import assert from "node:assert/strict";
import { test } from "node:test";

import type { AppSession } from "../app/app-session.ts";
import { fileTextQuery } from "./files-queries.ts";

const SESSION = { environment: { key: "vps" } } as AppSession;

test("opening a file always revalidates; a short stale time only dedupes prefetch", () => {
  const query = fileTextQuery(SESSION, "c1", "a.ts", null);

  assert.equal(query.refetchOnMount, "always");
  assert.ok(query.staleTime <= 5_000);
});
