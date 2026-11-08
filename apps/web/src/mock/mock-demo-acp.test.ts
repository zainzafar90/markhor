import assert from "node:assert/strict";
import { test } from "node:test";

import { pickerFor } from "../harness/harness-choice.ts";
import { createDemoMockApi } from "./mock-demo.ts";

test("the demo server offers its ACP agents in the harness picker", () => {
  const api = createDemoMockApi({ perf: false, empty: true, projects: 1 });
  const { harnesses, acp_agents } = api.server.environment();
  const picker = pickerFor(harnesses, null, acp_agents);

  assert.ok(picker.kind === "choose" && picker.options.includes("acp:hermes"));
});
