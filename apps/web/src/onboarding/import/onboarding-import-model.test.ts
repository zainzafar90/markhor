import assert from "node:assert/strict";
import { test } from "node:test";

import type { ImportCandidate } from "../../contract/transfer/session-import-contract.ts";
import { accountsLine, importCopy, importable } from "./onboarding-import-model.ts";

function candidate(
  title: string,
  projectId: string | null,
  harnesses: ImportCandidate["harnesses"],
  accounts: string[] = [],
) {
  return {
    path: `/home/zain/${title}`,
    title,
    harnesses,
    sessions: 2,
    last_active_ms: 1,
    project_id: projectId,
    accounts,
  } satisfies ImportCandidate;
}

test("only folders that are not projects yet can be imported", () => {
  const rows = [
    candidate("app", null, ["claude"]),
    candidate("site", "01920000-0000-7000-8000-00000000a001", ["codex"]),
  ];

  assert.deepEqual(
    importable(rows).map((row) => row.title),
    ["app"],
  );
});

test("each state has one line of copy with a note", () => {
  assert.equal(importCopy({ kind: "pending" }).action, null);
  assert.equal(importCopy({ kind: "failed", message: "no" }).action, "Try again");
  assert.equal(importCopy({ kind: "empty" }).action, null);
});

test("the button counts the folders and names their agents", () => {
  const one = importCopy({ kind: "ready", rows: [candidate("a", null, ["claude"])], more: false });
  const many = importCopy({
    kind: "ready",
    rows: [candidate("a", null, ["claude"]), candidate("b", null, ["codex", "claude"])],
    more: true,
  });

  assert.equal(one.action, "Import 1 project");
  assert.equal(one.note, "From Claude Code history.");
  assert.equal(many.action, "Import 2 projects");
  assert.equal(many.note, "From Claude Code and Codex history. Newest 2 shown.");
});

test("accounts show only when the folders span more than one", () => {
  const same = [
    candidate("a", null, ["claude"], ["Default"]),
    candidate("b", null, [], ["Default"]),
  ];
  const split = [
    candidate("a", null, ["claude"], ["Default", "Work"]),
    candidate("b", null, ["codex"], ["Work"]),
  ];

  assert.equal(accountsLine([]), null);
  assert.equal(accountsLine(same), null);
  assert.equal(accountsLine(split), "Accounts: Default, Work.");
});

test("the ready note carries the accounts line when there is one", () => {
  const rows = [
    candidate("a", null, ["claude"], ["Default"]),
    candidate("b", null, ["claude"], ["Work"]),
  ];

  assert.equal(
    importCopy({ kind: "ready", rows, more: false }).note,
    "From Claude Code history. Accounts: Default, Work.",
  );
});
