import assert from "node:assert/strict";
import { test } from "node:test";

import { cleanName, prepareAttachment } from "./attachment-prepare.ts";

const ID = "01920000-0000-7000-8000-0000000a7001";
const MIB = 1024 * 1024;

function u32(value: number): number[] {
  return [(value >>> 24) & 255, (value >>> 16) & 255, (value >>> 8) & 255, value & 255];
}

function png(width: number, height: number, padding = 0): File {
  const head = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, ...u32(13), 0x49, 0x48, 0x44, 0x52];

  return new File(
    [new Uint8Array([...head, ...u32(width), ...u32(height)]), new Uint8Array(padding)],
    "a.png",
    {
      type: "image/png",
    },
  );
}

function box(type: string, payload: number[]): number[] {
  return [...u32(8 + payload.length), ...[...type].map((char) => char.charCodeAt(0)), ...payload];
}

function heic(width: number, height: number): File {
  const ispe = box("ispe", [0, 0, 0, 0, ...u32(width), ...u32(height)]);
  const meta = box("meta", [0, 0, 0, 0, ...box("iprp", box("ipco", ispe))]);

  return new File([new Uint8Array(meta)], "IMG_0001.HEIC", { type: "" });
}

test("a plain file is prepared as a file with its own name and size", async () => {
  const file = new File(["hello"], "notes.txt", { type: "text/plain" });
  const result = await prepareAttachment(file, ID, [], 1);

  assert.ok(result.ok);
  assert.deepEqual(result.prepared.body, {
    attachment_id: ID,
    name: "notes.txt",
    mime: "text/plain",
    kind: "file",
    size: 5,
  });
});

test("an image over 50 MB is refused before any decode", async () => {
  const result = await prepareAttachment(png(100, 100, 51 * MIB), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /up to 10 MB/);
});

test("an image over 10 MB is sent to be shrunk, and refused where nothing can", async () => {
  const result = await prepareAttachment(png(100, 100, 11 * MIB), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /cannot process images/);
});

test("an image over 5 MB is sent to be shrunk so Claude takes it inline", async () => {
  const result = await prepareAttachment(png(100, 100, 6 * MIB), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /cannot process images/);
});

test("a shrinkable image is not charged 10 MB against a nearly full message", async () => {
  const staged = [{ size: 45 * MIB }];
  const result = await prepareAttachment(png(100, 100, 11 * MIB), ID, staged, 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /cannot process images/);
});

test("a gif over 10 MB is refused, not flattened", async () => {
  const gif = new File([new Uint8Array(11 * MIB)], "a.gif", { type: "image/gif" });
  const result = await prepareAttachment(gif, ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /up to 10 MB/);
});

test("an image whose header says over 64 MP is refused before decode", async () => {
  const result = await prepareAttachment(png(10_000, 9_000), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /64 MP/);
});

test("an image still goes up with its size when no thumbnail can be made", async () => {
  const result = await prepareAttachment(png(1440, 900), ID, [], 1);

  assert.ok(result.ok);
  assert.equal(result.prepared.body.kind, "image");
  assert.equal(result.prepared.body.width, 1440);
  assert.equal(result.prepared.body.thumbnail, undefined);
});

test("a 100 MP heic is refused by its metadata before decode", async () => {
  const result = await prepareAttachment(heic(10_000, 10_000), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /64 MP/);
});

test("a heic that cannot be decoded here is refused with a way out", async () => {
  const result = await prepareAttachment(heic(4032, 3024), ID, [], 1);

  assert.ok(!result.ok);
  assert.match(result.reason, /JPEG/);
});

test("file names lose control characters and stay within 255 characters", () => {
  assert.equal(cleanName("a\u0000b\nc.txt", "file"), "abc.txt");
  assert.equal(cleanName("   ", "file"), "file");
  assert.equal([...cleanName("x".repeat(300), "file")].length, 255);
});
