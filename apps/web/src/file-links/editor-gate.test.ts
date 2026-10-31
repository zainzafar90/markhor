import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { checkInsideFolder } from "./editor-gate.ts";

const FILE: FileText = {
  environment_id: "e",
  root_id: null,
  path: "a.ts",
  size: 1,
  text: "x",
  truncated: false,
  exact: null,
  edit: { kind: "read_only", reason: "edits_disabled" },
};

function rejected(code: ErrorCode): ApiResult<FileText> {
  return {
    kind: "rejected",
    status: 400,
    retryAfterMs: null,
    error: { environment_id: null, error: code, message: "server text" },
  };
}

const gate = (result: ApiResult<FileText>) => checkInsideFolder(result);

test("a readable file inside the folder may open in the editor", () => {
  assert.deepEqual(gate({ kind: "ok", status: 200, value: FILE }), { kind: "inside" });
});

test("a binary file is still inside the folder, so it may open", () => {
  assert.deepEqual(gate(rejected("unsupported")), { kind: "inside" });
});

test("a symlink that leaves the folder is refused", () => {
  const verdict = gate(rejected("path_outside_home"));

  assert.equal(verdict.kind, "refused");
  assert.match(verdict.kind === "refused" ? verdict.message : "", /outside/);
});

test("a file that moved says so", () => {
  assert.deepEqual(gate(rejected("path_not_found")), {
    kind: "refused",
    message: "File not found (it may have moved).",
  });
});

test("any other answer fails closed instead of opening", () => {
  for (const code of ["invalid", "persistence_failed", "unauthorized"] as const) {
    assert.equal(gate(rejected(code)).kind, "refused", code);
  }

  assert.equal(gate({ kind: "unknown", reason: "offline" }).kind, "refused");
});
