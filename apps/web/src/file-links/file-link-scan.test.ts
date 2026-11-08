import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import { test } from "node:test";

import { fileIndex, mayNameFile, resolveFileRef, scanFileRefs } from "./file-link-scan.ts";

const ROOT = "/Users/me/app";
const FILES = [
  "README.md",
  "src/a.ts",
  "src/b.tsx",
  "docs/release notes/october plan.md",
  "Makefile",
  ".markhor-worktrees/w1/src/a.ts",
];
const index = fileIndex(ROOT, FILES);
const at = (raw: string) => resolveFileRef(raw, index);

const found = (raw: string) => {
  const ref = at(raw);

  return ref && [ref.path, ref.line, ref.column, ref.endLine];
};

test("every position form gives the same line and column", () => {
  assert.deepEqual(found("src/a.ts"), ["src/a.ts", null, null, null]);
  assert.deepEqual(found("src/a.ts:12"), ["src/a.ts", 12, null, null]);
  assert.deepEqual(found("src/a.ts:12:5"), ["src/a.ts", 12, 5, null]);
  assert.deepEqual(found("src/a.ts#L12"), ["src/a.ts", 12, null, null]);
  assert.deepEqual(found("src/a.ts#L12C5"), ["src/a.ts", 12, 5, null]);
  assert.deepEqual(found("src/a.ts#L12-L20"), ["src/a.ts", 12, null, 20]);
});

test("a bare line range gives the first and last line", () => {
  assert.deepEqual(found("src/a.ts#L12-20"), ["src/a.ts", 12, null, 20]);
  assert.deepEqual(found("src/a.ts:12-20"), ["src/a.ts", 12, null, 20]);
});

test("a line or column of 0 means no position", () => {
  assert.deepEqual(at("src/a.ts:0"), { path: "src/a.ts", line: null, column: null, endLine: null });
  assert.equal(at("src/a.ts:12:0")?.column, null);
  assert.equal(at("src/a.ts#L0")?.line, null);
});

test("trailing punctuation and unbalanced brackets are trimmed", () => {
  for (const raw of [
    "src/a.ts,",
    "src/a.ts.",
    "(src/a.ts)",
    "src/a.ts)",
    "[src/a.ts]",
    "src/a.ts?!",
  ]) {
    assert.equal(at(raw)?.path, "src/a.ts", raw);
  }

  assert.equal(at("src/a.ts:12:5:")?.column, 5);
  assert.equal(at("(src/a.ts:12).")?.line, 12);
});

test("an absolute path under the chat folder becomes relative", () => {
  assert.equal(at(`${ROOT}/src/a.ts:3`)?.path, "src/a.ts");
  assert.equal(at("./src/a.ts")?.path, "src/a.ts");
  assert.equal(
    at(`${ROOT}/.markhor-worktrees/w1/src/a.ts`)?.path,
    ".markhor-worktrees/w1/src/a.ts",
  );
});

test("paths outside the chat folder never link", () => {
  for (const raw of ["/etc/hosts", "~/src/a.ts", "/Users/me/app2/src/a.ts", "../src/a.ts"]) {
    assert.equal(at(raw), null, raw);
  }
});

test("dot segments never resolve even when the file is listed", () => {
  const tricky = fileIndex(ROOT, ["src/a.ts", "src/../src/a.ts", "src/./a.ts", "src//a.ts"]);

  for (const raw of ["src/../src/a.ts", `${ROOT}/src/../src/a.ts`, "src/./a.ts", "src//a.ts"]) {
    assert.equal(resolveFileRef(raw, tricky), null, raw);
  }

  assert.equal(at("src/a.ts\0"), null);
});

test("names that are not in the file list never link", () => {
  for (const raw of ["v1.2.3", "example.com", "src/missing.ts", "https://x.dev/src/a.ts", "a.ts"]) {
    assert.equal(at(raw), null, raw);
  }
});

test("files without an extension link when listed", () => {
  assert.equal(at("Makefile:4")?.path, "Makefile");
});

test("scanning keeps every character of the text", () => {
  const text =
    "error src/a.ts:12:5: bad\n  at (src/b.tsx#L3-L9), see README.md.\nv1.2.3 /etc/hosts";
  const parts = scanFileRefs(text, index);

  assert.equal(parts.map((part) => part.text).join(""), text);
  assert.deepEqual(
    parts.flatMap((part) => (part.kind === "ref" ? [part.ref.path] : [])),
    ["src/a.ts", "src/b.tsx", "README.md"],
  );
});

test("a link covers the path and its position but not the punctuation", () => {
  const parts = scanFileRefs("see (src/a.ts:12).", index);
  const link = parts.find((part) => part.kind === "ref");

  assert.equal(link?.text, "src/a.ts:12");
});

test("only quoted paths with spaces link", () => {
  const quoted = scanFileRefs('open "docs/release notes/october plan.md" now', index);
  const bare = scanFileRefs("open docs/release notes/october plan.md now", index);

  assert.equal(
    quoted.find((part) => part.kind === "ref")?.text,
    "docs/release notes/october plan.md",
  );
  assert.equal(
    bare.some((part) => part.kind === "ref"),
    false,
  );
});

test("text with nothing to link comes back as one part", () => {
  assert.deepEqual(scanFileRefs("nothing here", index), [{ kind: "text", text: "nothing here" }]);
  assert.deepEqual(scanFileRefs("", index), []);
});

/* minimum run is the true cost */
const SCAN_BUDGET_MS = 5;

test("a 4 KiB tool preview scans well inside the budget", () => {
  const files = Array.from({ length: 25_000 }, (_, n) => `pkg/mod${n}/file${n}.ts`);
  const big = fileIndex(ROOT, files);
  const line = "src/a.ts:12:5 error TS2322: type 'string' is not assignable at pkg/mod7/file7.ts\n";
  const text = line.repeat(Math.ceil(4096 / line.length)).slice(0, 4096);
  const times = Array.from({ length: 7 }, () => {
    const start = performance.now();

    scanFileRefs(text, big);

    return performance.now() - start;
  });

  assert.ok(Math.min(...times) < SCAN_BUDGET_MS, `scan took ${Math.min(...times).toFixed(2)} ms`);
});

test("an extensionless name with a position can start the file list load", () => {
  assert.equal(mayNameFile("Makefile:4"), true);
  assert.equal(mayNameFile("Makefile#L4"), true);
  assert.equal(mayNameFile("src/a.ts"), true);
  assert.equal(mayNameFile("nothing here"), false);
  assert.equal(mayNameFile("time 10:30"), true);
});

test("a token of many closing brackets trims in linear time", () => {
  const token = `src/a.ts${")".repeat(200_000)}`;
  const start = performance.now();

  assert.equal(at(token)?.path, "src/a.ts");
  assert.ok(performance.now() - start < 250, "trimming grew with the token squared");
});

test("a balanced pair inside a name survives while stray closers trim", () => {
  const spaced = fileIndex(ROOT, ["src/a(1).ts"]);

  assert.equal(resolveFileRef("(src/a(1).ts)", spaced)?.path, "src/a(1).ts");
  assert.equal(resolveFileRef("src/a(1).ts))", spaced)?.path, "src/a(1).ts");
});
