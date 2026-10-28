import assert from "node:assert/strict";
import { test } from "node:test";

import type { AppSession } from "../app/app-session.ts";
import { scriptRunsQuery } from "./script-queries.ts";

test("an idle script list keeps discovering other devices' starts", () => {
  const session = { environment: { key: "test" } } as AppSession;
  const query = scriptRunsQuery(session, "chat");

  assert.equal(query.refetchInterval({ state: { data: [] } }), 5000);
});
