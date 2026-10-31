import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiffFile, DiffPatch } from "../contract/git/git-contract.ts";
import { patchLines } from "./diff-patch.ts";
import { diffNotices, diffTotals, formatBytes, openAtFirst, patchNote } from "./diff-summary.ts";

function file(path: string, patch: DiffPatch, counts: [number, number] | null = [1, 1]): DiffFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: counts?.[0] ?? null,
    deletions: counts?.[1] ?? null,
    patch,
  };
}

test("patch lines carry old and new numbers from each hunk", () => {
  const lines = patchLines(
    "@@ -3,2 +3,3 @@ fn\n keep\n-old\n+new\n+more\n\\ No newline at end of file\n",
  );

  assert.deepEqual(
    lines.map((line) => [line.kind, line.oldNo, line.newNo, line.text]),
    [
      ["hunk", null, null, "@@ -3,2 +3,3 @@ fn"],
      ["context", 3, 3, "keep"],
      ["del", 4, null, "old"],
      ["add", null, 4, "new"],
      ["add", null, 5, "more"],
      ["meta", null, null, "\\ No newline at end of file"],
    ],
  );
});

test("markup in a patch stays text", () => {
  const [line] = patchLines("+<img src=x onerror=alert(1)>");

  assert.equal(line?.text, "<img src=x onerror=alert(1)>");
});

test("binary and too-large files say why, and the caps show as notices", () => {
  assert.equal(patchNote({ kind: "binary" }), "Binary file, not shown");
  assert.equal(patchNote({ kind: "too_large", bytes: 412_000 }), "Too large to show (402 KB)");
  assert.equal(patchNote({ kind: "text", text: "" }), null);
  assert.equal(formatBytes(3 * 1024 * 1024), "3.0 MB");

  const files = [
    file("a", { kind: "too_large", bytes: 300_000 }),
    file("b", { kind: "binary" }, null),
  ];

  assert.deepEqual(diffNotices({ files, truncated: false }).length, 1);
  assert.match(diffNotices({ files, truncated: true })[0] ?? "", /first 500 changed files/);
  assert.deepEqual(diffNotices({ files: [], truncated: false }), []);
  assert.deepEqual(diffTotals(files), { files: 2, additions: 1, deletions: 1 });
});

test("only the first files open on a huge diff", () => {
  const big = { kind: "text" as const, text: "+x\n".repeat(1_000) };
  const files = [file("a", big), file("b", big), file("c", { kind: "binary" })];

  assert.deepEqual([...openAtFirst(files)], ["a"]);
  assert.deepEqual(
    [...openAtFirst([file("z", { kind: "text", text: "+x\n".repeat(5_000) })])],
    ["z"],
  );
});
