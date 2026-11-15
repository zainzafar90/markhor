import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { SHOW_FILE_TOOL } from "../show-tool-output.ts";
import { artifactsOf } from "./artifacts-list.ts";
import { artifactRowLabel, artifactsLabel } from "./artifacts-text.ts";

type ShownSpec = [path: string, kind: "image" | "file", size: number];

let counter = 0;

function base(): Pick<Block, "block_id" | "ordinal" | "command_id" | "run_id"> {
  counter += 1;

  return { block_id: `b${counter}`, ordinal: counter, command_id: null, run_id: null };
}

function user(text: string): Block {
  return { ...base(), kind: "user_text", text, status: "completed", recovery: null };
}

function tool(name: string, output: string | null, patch: Partial<Block> = {}): Block {
  return {
    ...base(),
    kind: "tool",
    tool_id: "t",
    name,
    input_preview: "{}",
    input_blob_id: null,
    is_error: false,
    output_preview: output,
    blob_id: null,
    ...patch,
  } as Block;
}

function card(files: ShownSpec[], caption?: string, patch: Partial<Block> = {}): Block {
  const list = files.map(([path, kind, size]) => ({ path, kind, size }));

  return tool(SHOW_FILE_TOOL, JSON.stringify({ files: list, caption }), patch);
}

function paths(blocks: Block[]): string[] {
  return artifactsOf(blocks).map((entry) => entry.path);
}

test("no cards means no artifacts", () => {
  assert.deepEqual(artifactsOf([]), []);
  assert.deepEqual(artifactsOf([user("hi"), tool("Read", "x")]), []);
});

test("a card's files keep card order and share the caption", () => {
  const found = artifactsOf([
    card(
      [
        ["a.png", "image", 5],
        ["b.md", "file", 7],
      ],
      "The result",
    ),
  ]);

  assert.equal(found.length, 2);
  assert.equal(found[0]?.path, "a.png");
  assert.equal(found[1]?.kind, "file");
  assert.equal(found[1]?.size, 7);
  assert.equal(found[1]?.caption, "The result");
});

test("the newest card comes first", () => {
  assert.deepEqual(paths([card([["old.png", "image", 1]]), card([["new.png", "image", 1]])]), [
    "new.png",
    "old.png",
  ]);
});

test("a path shown twice counts once at its latest card", () => {
  const found = artifactsOf([
    card([["a.png", "image", 1]], "first"),
    card([["b.png", "image", 1]]),
    card([["a.png", "image", 9]], "second"),
  ]);

  assert.equal(found.length, 2);
  assert.equal(found[0]?.path, "a.png");
  assert.equal(found[0]?.caption, "second");
  assert.equal(found[0]?.size, 9);
});

test("a path twice in one card counts once", () => {
  assert.deepEqual(
    paths([
      card([
        ["a.png", "image", 1],
        ["a.png", "image", 1],
      ]),
    ]),
    ["a.png"],
  );
});

test("name and folder split at the last slash", () => {
  const found = artifactsOf([
    card([
      ["public/img/hero.png", "image", 1],
      ["notes.md", "file", 1],
    ]),
  ]);

  assert.equal(found[0]?.name, "hero.png");
  assert.equal(found[0]?.folder, "public/img");
  assert.equal(found[1]?.folder, "");
});

test("the turn is the nearest earlier user message", () => {
  const found = artifactsOf([
    card([["early.png", "image", 1]]),
    user("\n  Make a chart\nof sales"),
    card([["a.png", "image", 1]]),
    user("Now the logo"),
    card([["b.png", "image", 1]]),
  ]);

  assert.equal(found[0]?.from, "Now the logo");
  assert.equal(found[1]?.from, "Make a chart");
  assert.equal(found[2]?.from, null);
});

test("a long first line is cut at sixty characters", () => {
  const found = artifactsOf([user("é".repeat(80)), card([["a", "file", 1]])]);
  const from = found[0]?.from ?? "";

  assert.equal([...from].length, 60);
  assert.ok(from.endsWith("…"));
});

test("a rewound card, an unreadable card and other tools are skipped", () => {
  const good = JSON.stringify({ files: [{ path: "a.png", kind: "image", size: 1 }] });

  assert.deepEqual(
    paths([
      card([["gone.png", "image", 1]], undefined, { rewound: "r" }),
      tool(SHOW_FILE_TOOL, good, { is_error: true }),
      tool(SHOW_FILE_TOOL, '{"files":'),
      tool("Read", good),
    ]),
    [],
  );
});

test("each entry carries its turn and its place in the card", () => {
  const found = artifactsOf([
    user("one"),
    card([["a.html", "file", 1]]),
    user("two"),
    card([
      ["b.png", "image", 1],
      ["c.png", "image", 1],
    ]),
  ]);
  const at = (path: string) => found.find((entry) => entry.path === path);

  assert.equal(at("a.html")?.turn, 1);
  assert.equal(at("c.png")?.turn, 2);
  assert.equal(at("c.png")?.slot, 1);
});

test("the chip label counts items", () => {
  assert.equal(artifactsLabel(1), "Artifacts, 1 item");
  assert.equal(artifactsLabel(5), "Artifacts, 5 items");
});

test("a row reads name, kind, caption and whether it is gone", () => {
  const [entry] = artifactsOf([card([["a.png", "image", 1]], "Login page")]);

  assert.ok(entry);
  const shown = { ...entry, edited: false };

  assert.equal(artifactRowLabel(shown, false), "a.png, image, Login page");
  assert.equal(artifactRowLabel(shown, true), "a.png, image, Login page, not available");
  assert.equal(
    artifactRowLabel({ ...shown, edited: true }, false),
    "a.png, image, edited, Login page",
  );
});
