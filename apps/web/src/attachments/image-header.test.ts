import assert from "node:assert/strict";
import { test } from "node:test";

import { readHeicSize, readImageSize, tooManyPixels } from "./image-header.ts";

function bytes(...parts: Array<number[] | string>): Uint8Array {
  const flat = parts.flatMap((part) =>
    typeof part === "string" ? [...part].map((char) => char.charCodeAt(0)) : part,
  );

  return new Uint8Array(flat);
}

const u32 = (value: number): number[] => [
  (value >>> 24) & 255,
  (value >>> 16) & 255,
  (value >>> 8) & 255,
  value & 255,
];

const u16 = (value: number): number[] => [(value >> 8) & 255, value & 255];

function box(type: string, payload: number[]): number[] {
  return [...u32(8 + payload.length), ...[...type].map((char) => char.charCodeAt(0)), ...payload];
}

test("png size comes from the IHDR header", () => {
  const png = bytes([0x89], "PNG\r\n", [0x1a, 0x0a], u32(13), "IHDR", u32(1440), u32(900));

  assert.deepEqual(readImageSize(png, "image/png"), { width: 1440, height: 900 });
});

test("gif size is little endian after the signature", () => {
  assert.deepEqual(readImageSize(bytes("GIF89a", [0x40, 0x01, 0xf0, 0x00]), "image/gif"), {
    width: 320,
    height: 240,
  });
});

test("jpeg size skips earlier segments to the frame header", () => {
  const app0 = [0xff, 0xe0, ...u16(6), 1, 2, 3, 4];
  const sof = [0xff, 0xc0, ...u16(11), 8, ...u16(3000), ...u16(4000), 3, 0, 0];
  const jpeg = bytes([0xff, 0xd8], app0, sof);

  assert.deepEqual(readImageSize(jpeg, "image/jpeg"), { width: 4000, height: 3000 });
});

test("webp lossy, lossless and extended headers all give a size", () => {
  const head = (chunk: string): number[] => [...bytes("RIFF", u32(0), "WEBP", chunk)];
  const lossy = bytes(head("VP8 "), u32(0), [0, 0, 0, 0x9d, 0x01, 0x2a], [0x80, 0x02, 0xe0, 0x01]);
  const lossless = bytes(head("VP8L"), u32(0), [0x2f, 0x3f, 0xc0, 0x37, 0x00]);
  const extended = bytes(head("VP8X"), u32(0), [0, 0, 0, 0], [0x3f, 0x01, 0x00, 0xef, 0x00, 0x00]);

  assert.deepEqual(readImageSize(lossy, "image/webp"), { width: 640, height: 480 });
  assert.deepEqual(readImageSize(lossless, "image/webp"), { width: 64, height: 224 });
  assert.deepEqual(readImageSize(extended, "image/webp"), { width: 320, height: 240 });
});

test("a broken header reads as unknown, not as zero", () => {
  assert.equal(readImageSize(bytes("nope"), "image/png"), null);
});

test("heic size is the largest ispe box inside meta / iprp / ipco", () => {
  const ispe = (width: number, height: number) =>
    box("ispe", [0, 0, 0, 0, ...u32(width), ...u32(height)]);
  const ipco = box("ipco", [...ispe(512, 512), ...ispe(10_000, 10_000)]);
  const meta = box("meta", [0, 0, 0, 0, ...box("hdlr", [0, 0, 0, 0]), ...box("iprp", ipco)]);
  const file = new Uint8Array([...box("ftyp", [...u32(0)]), ...meta]);
  const size = readHeicSize(file);

  assert.deepEqual(size, { width: 10_000, height: 10_000 });
  assert.equal(size !== null && tooManyPixels(size), true);
  assert.equal(readHeicSize(new Uint8Array(box("ftyp", []))), null);
});

test("a 12 mp photo decodes and a 100 mp one is refused before decode", () => {
  assert.equal(tooManyPixels({ width: 4032, height: 3024 }), false);
  assert.equal(tooManyPixels({ width: 10_000, height: 10_000 }), true);
});
