import assert from "node:assert/strict";
import { test } from "node:test";

import type { AppSession } from "../../app/app-session.ts";
import { stashQuery } from "./stash-queries.ts";

test("an open stash refreshes to discover another device's changes", () => {
  const session = { environment: { key: "test" } } as AppSession;
  const query = stashQuery(session, true);

  assert.equal(query.refetchInterval, 1000);
  assert.equal(stashQuery(session, false).enabled, false);
});
