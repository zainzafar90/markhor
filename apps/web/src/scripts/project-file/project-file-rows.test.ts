import assert from "node:assert/strict";
import { test } from "node:test";

import { readProjectFile, type ProjectFile } from "./project-file-contract.ts";
import { fileScriptRows, viewOf } from "./project-file-rows.ts";

const script = (name: string) => ({ name, command: "x", timeout_secs: 60 });
const file = (patch: Partial<ProjectFile>): ProjectFile => ({
  environment_id: "e",
  project_id: "p",
  found: true,
  scripts: [],
  ignored: [],
  problem: null,
  ...patch,
});

test("a file script with a saved twin says the saved one wins", () => {
  const rows = fileScriptRows(file({ scripts: [script("dev"), script("lint")] }), [script("dev")]);

  assert.match(rows[0]?.note ?? "", /saved one is used/);
  assert.match(rows[1]?.note ?? "", /Not run yet/);
});

test("the view is empty, problem or found", () => {
  assert.equal(viewOf(file({ found: false })).kind, "empty");
  assert.deepEqual(viewOf(file({ problem: "not valid JSON" })), {
    kind: "problem",
    message: "not valid JSON",
  });
  assert.equal(viewOf(file({})).kind, "found");
});

test("the reader takes the server reply and refuses a bad ignored list", () => {
  const id = "01920000-0000-7000-8000-000000001001";
  const reply = {
    environment_id: id,
    project_id: id,
    found: true,
    scripts: [],
    ignored: ["extra"],
    problem: null,
  };

  assert.deepEqual(readProjectFile(reply).ignored, ["extra"]);
  assert.throws(() => readProjectFile({ ...reply, ignored: [1] }));
});
