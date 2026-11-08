import assert from "node:assert/strict";
import { test } from "node:test";

import type { AppSession } from "../app/app-session.ts";
import { importStatusQuery } from "./import-status-queries.ts";

test("terminal status never polls; focus refreshes it", () => {
  const session = { environment: { key: "test" } } as AppSession;
  const query = importStatusQuery(session, "c1");

  assert.equal("refetchInterval" in query, false);
  assert.equal(query.refetchOnWindowFocus, true);
});
