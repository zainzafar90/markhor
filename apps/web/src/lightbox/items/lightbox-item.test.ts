import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import {
  lightboxItemsOf,
  openingFor,
  pathItem,
  urlItem,
  type LoadedImages,
} from "./lightbox-item.ts";

function ref(id: string, kind: "image" | "file" = "image"): AttachmentRef {
  return {
    attachment_id: id,
    name: `${id}.jpg`,
    mime: "image/jpeg",
    kind,
    size: 10,
    width: 100,
    height: 50,
    thumbnail: true,
  };
}

const base = { ordinal: 1, command_id: null, run_id: "r" };

function user(id: string, attachments: AttachmentRef[]): Block {
  return {
    ...base,
    block_id: `user:${id}`,
    kind: "user_text",
    text: "look",
    status: "completed",
    recovery: null,
    attachments,
  };
}

function tool(id: string, extra: Partial<Extract<Block, { kind: "tool" }>>): Block {
  return {
    ...base,
    block_id: `tool:${id}`,
    kind: "tool",
    tool_id: id,
    name: "Bash",
    input_preview: "{}",
    input_blob_id: null,
    is_error: false,
    output_preview: null,
    blob_id: null,
    ...extra,
  };
}

function shown(id: string, paths: string[]): Block {
  const files = paths.map((path) => ({ path, size: 10, kind: "image" }));

  return tool(id, { name: "mcp__markhor__show_file", output_preview: JSON.stringify({ files }) });
}

function loaded(sent: string[], keptIds: string[], paths: string[]): LoadedImages {
  return {
    sentThumb: (id) => (sent.includes(id) ? `blob:thumb-${id}` : null),
    keptImage: (id) => (keptIds.includes(id) ? `blob:kept-${id}` : null),
    path: (path) => paths.includes(path),
  };
}

const keys = (items: readonly { key: string }[]): string[] => items.map((item) => item.key);

test("sent, kept and shown images come in transcript order", () => {
  const blocks = [
    user("u1", [ref("a"), ref("note", "file"), ref("b")]),
    tool("k", { images: [ref("c")] }),
    shown("s", ["public/hero.png"]),
  ];
  const items = lightboxItemsOf(blocks, loaded(["a", "b", "note"], ["c"], ["public/hero.png"]));

  assert.deepEqual(keys(items), ["att:a", "att:b", "att:c", "path:public/hero.png"]);
  assert.equal(items[0]?.thumb, "blob:thumb-a");
  assert.equal(items[2]?.thumb, "blob:kept-c");
});

test("the same attachment shown twice appears once", () => {
  const blocks = [
    user("u1", [ref("a")]),
    tool("k", { images: [ref("a")] }),
    user("u2", [ref("a")]),
  ];

  assert.deepEqual(keys(lightboxItemsOf(blocks, loaded(["a"], ["a"], []))), ["att:a"]);
});

test("images not loaded yet are skipped", () => {
  const blocks = [
    user("u1", [ref("a"), ref("b")]),
    tool("k", { images: [ref("c")] }),
    shown("s", ["one.png", "two.png"]),
  ];
  const items = lightboxItemsOf(blocks, loaded(["b"], [], ["two.png"]));

  assert.deepEqual(keys(items), ["att:b", "path:two.png"]);
});

test("a path read by a step is listed once loaded", () => {
  const read = tool("r", {
    facts: { kind: "read", target: "/p/shot.png", added: null, removed: null },
  });

  assert.deepEqual(keys(lightboxItemsOf([read], loaded([], [], ["/p/shot.png"]))), [
    "path:/p/shot.png",
  ]);
  assert.deepEqual(keys(lightboxItemsOf([read], loaded([], [], []))), []);
});

test("opening finds the image in the list", () => {
  const items = [pathItem("a.png"), pathItem("b.png"), pathItem("c.png")];

  assert.equal(openingFor(items, pathItem("b.png")).start, 1);
  assert.equal(openingFor(items, pathItem("b.png")).items.length, 3);
});

test("an image outside the list opens alone", () => {
  const opening = openingFor([pathItem("a.png")], urlItem("blob:x", "x.png"));

  assert.equal(opening.items.length, 1);
  assert.equal(opening.start, 0);
  assert.equal(opening.items[0]?.key, "url:blob:x");
});
