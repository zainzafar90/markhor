import assert from "node:assert/strict";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readSteerQueued } from "./queue-edit-contract.ts";

const RUN = "01920000-0000-7000-8000-00000000f001";

test("Send now without an environment id reads it as null", () => {
  assert.deepEqual(readSteerQueued({ expected_run_id: RUN, text: "go" }), {
    expected_run_id: RUN,
    expected_environment_id: null,
    text: "go",
  });
  assert.equal(parseWith(readSteerQueued, { expected_run_id: "run", text: "go" }).ok, false);
});
