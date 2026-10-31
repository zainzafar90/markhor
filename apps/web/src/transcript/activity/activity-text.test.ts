import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clampLabel,
  MAX_LABEL,
  previewField,
  shortPath,
  thoughtLine,
  thoughtTail,
} from "./activity-text.ts";

test("clamp keeps the label inside the limit and marks the cut", () => {
  const long = "x".repeat(300);
  const cut = clampLabel(long);

  assert.equal(cut.length, MAX_LABEL);
  assert.ok(cut.endsWith("…"));
  assert.equal(clampLabel("short"), "short");
});

test("clamp flattens newlines so the label stays one line", () => {
  assert.equal(clampLabel("  a\n\n  b\tc "), "a b c");
});

test("field read tolerates a preview cut inside the value", () => {
  assert.equal(previewField('{"command":"pnpm te', ["command"]), "pnpm te");
});

test("field read decodes escapes the agent put in a command", () => {
  assert.equal(previewField('{"command":"echo \\"hi\\"\\nls"}', ["command"]), 'echo "hi"\nls');
});

test("field read takes the first known key that is present", () => {
  assert.equal(
    previewField('{"filePath":"/a/b.ts","path":"/c"}', ["file_path", "filePath"]),
    "/a/b.ts",
  );
});

test("field read returns null when no known field is there", () => {
  assert.equal(previewField('{"other":1}', ["command"]), null);
  assert.equal(previewField("not json", ["command"]), null);
});

test("field read finds a path inside nested codex changes", () => {
  const preview = '{"changes":[{"kind":"add","path":"/w/a.rs"}]}';

  assert.equal(previewField(preview, ["path"]), "/w/a.rs");
});

test("short path keeps the file name and two folders", () => {
  assert.equal(shortPath("/Users/z/proj/apps/web/src/app.tsx"), "…/web/src/app.tsx");
  assert.equal(shortPath("src/app.tsx"), "src/app.tsx");
});

test("thought line prefers the last bold heading", () => {
  const text =
    "**Planning the change**\n\nFirst look.\n\n**Writing out full SVG path commands**\n\nMore.";

  assert.equal(thoughtLine(text), "Writing out full SVG path commands");
});

test("thought line without a heading takes the first sentence of the last paragraph", () => {
  const text = "Old paragraph here.\n\nNow I will check the config. Then the tests.";

  assert.equal(thoughtLine(text), "Now I will check the config.");
});

test("thought line shows a streaming sentence before it ends", () => {
  assert.equal(thoughtLine("Looking at the rout"), "Looking at the rout");
});

test("thought line drops markdown marks so the line reads as plain words", () => {
  assert.equal(
    thoughtLine("Reading `src/app.tsx` and [the docs](https://x.dev) now."),
    "Reading src/app.tsx and the docs now.",
  );
  assert.equal(thoughtLine("**Fixing `foo`**\n\nbody"), "Fixing foo");
  assert.equal(thoughtLine("- first step. then more"), "first step.");
});

test("thought line keeps a closing quote with its sentence", () => {
  assert.equal(thoughtLine('He said "stop." Then went on.'), 'He said "stop."');
});

test("thought line is null for empty or whitespace thinking", () => {
  assert.equal(thoughtLine(""), null);
  assert.equal(thoughtLine(" \n\n "), null);
});

test("thought line scans only the tail of a huge thought", () => {
  const huge = `**Old heading**\n\n${"filler words. ".repeat(20_000)}\n\nFresh paragraph. Rest.`;

  assert.equal(thoughtLine(huge), "Fresh paragraph.");
});

test("thought tail shows headings without their asterisks", () => {
  assert.deepEqual(thoughtTail("**Plan** the `fix`\nnext", 6), ["Plan the fix", "next"]);
});

test("thought tail masks secrets the agent thought about", () => {
  const lines = thoughtTail("key is sk-ant-abcdefghijklmnopqrstuvwxyz ok", 6);

  assert.ok(!lines.join("").includes("abcdefghijklmnop"), lines.join());
});

test("thought tail returns the last lines and drops blanks", () => {
  const text = "one\n\ntwo\nthree\n\nfour\nfive\nsix\nseven";

  assert.deepEqual(thoughtTail(text, 6), ["two", "three", "four", "five", "six", "seven"]);
});

const FILLER = "plain words about the build. ";

test("thought line hides a value whose key the tail cut removed", () => {
  const secret = "hunter2".repeat(600);

  assert.equal(thoughtLine(`token=${secret}\n\nChecking the config.`), "Checking the config.");
  assert.ok(!(thoughtLine(`token=${secret}`) ?? "").includes("hunter2"));
});

test("thought tail hides a value whose key the tail cut removed", () => {
  const lines = thoughtTail(`password=${"hunter2".repeat(900)}\nnext`, 6);

  assert.ok(!lines.join(" ").includes("hunter2"), lines.join());
  assert.equal(lines.at(-1), "next");
});

test("thought tail hides a value on the line after its key", () => {
  assert.deepEqual(thoughtTail("token=\nhunter2\nnext", 6), ["token=", "[hidden]", "next"]);
});

test("thought line hides a value after a blank line", () => {
  assert.ok(!(thoughtLine("the token:\n\nhunter2") ?? "").includes("hunter2"));
});

test("thought tail hides a value cut right after its key", () => {
  const cutAtKey = `${FILLER.repeat(150)}token=\n\nhunter2\nnext\n${FILLER.repeat(100)}`;
  const shown = thoughtTail(cutAtKey, 400).join(" ");

  assert.ok(!shown.includes("hunter2"), shown);
});

test("thought tail never starts inside a cut line", () => {
  const lines = thoughtTail(`Authorization: Bearer ${"word ".repeat(2_000)}\nlast`, 6);

  assert.deepEqual(lines, ["last"]);
});

test("thought tail hides a key that Markdown marks were hiding", () => {
  assert.deepEqual(thoughtTail("**token**=hunter2", 6), ["token=[hidden]"]);
  assert.deepEqual(thoughtTail("`password`: hunter2", 6), ["password: [hidden]"]);
  assert.ok(!thoughtTail("**token**=\nhunter2", 6).join(" ").includes("hunter2"));
});

test("thought line hides a value behind a marked key", () => {
  assert.ok(!(thoughtLine("Setting **token**= hunter2 now.") ?? "").includes("hunter2"));
});

test("a quoted value whose key is outside the window stays hidden", () => {
  const quoted = `password="${"hunter2 ".repeat(200)}"`;

  assert.ok(!(thoughtLine(quoted) ?? "").includes("hunter2"));
  assert.ok(!thoughtTail(quoted, 6).join(" ").includes("hunter2"));
  assert.ok(!thoughtTail(`${quoted}\nnext`, 6).join(" ").includes("hunter2"));
  assert.ok(!thoughtTail(`note\n${quoted}`, 6).join(" ").includes("hunter2"));
});

test("a long single line keeps a masked excerpt instead of vanishing", () => {
  const long = "I am thinking about the build. ".repeat(180);

  assert.ok((thoughtLine(long) ?? "").length > 0);
  assert.ok(thoughtTail(long, 6).length > 0);
});
