import assert from "node:assert/strict";
import { test } from "node:test";

import { classifyFile, imageOnlyName } from "./attachment-kind.ts";
import { checkLimits, formatBytes, shrinkUnder } from "./attachment-limits.ts";

const MIB = 1024 * 1024;

test("png, jpeg, gif and webp are images; svg and the rest are files", () => {
  assert.deepEqual(classifyFile({ name: "a.png", type: "image/png" }), {
    kind: "image",
    mime: "image/png",
  });
  assert.equal(classifyFile({ name: "a.webp", type: "image/webp" }).kind, "image");
  assert.equal(classifyFile({ name: "logo.svg", type: "image/svg+xml" }).kind, "file");
  assert.deepEqual(classifyFile({ name: "notes", type: "" }), {
    kind: "file",
    mime: "application/octet-stream",
  });
});

test("heic is found by type, or by extension when Finder drops the type", () => {
  assert.equal(classifyFile({ name: "IMG_1.HEIC", type: "image/heic" }).kind, "heic");
  assert.equal(classifyFile({ name: "IMG_1.heif", type: "" }).kind, "heic");
  assert.equal(classifyFile({ name: "IMG_1.HEIC", type: "application/octet-stream" }).kind, "heic");
  assert.equal(classifyFile({ name: "IMG_1.heic.txt", type: "text/plain" }).kind, "file");
});

test("an image without a type is still an image by its extension", () => {
  assert.deepEqual(classifyFile({ name: "shot.JPG", type: "" }), {
    kind: "image",
    mime: "image/jpeg",
  });
});

test("a nameless phone paste gets an image-time name", () => {
  assert.equal(imageOnlyName("", "image/png", 1_700_000_000_000), "image-1700000000000.png");
  assert.equal(imageOnlyName("image.png", "image/png", 1), "image.png");
});

test("each limit refuses only the file over it, with a reason", () => {
  assert.deepEqual(checkLimits({ kind: "image", size: 2 * MIB }, []), { ok: true });

  const image = checkLimits({ kind: "image", size: 11 * MIB }, []);
  const file = checkLimits({ kind: "file", size: 26 * MIB }, []);
  const total = checkLimits({ kind: "file", size: 20 * MIB }, [
    { size: 25 * MIB },
    { size: 9 * MIB },
  ]);
  const count = checkLimits(
    { kind: "file", size: 1 },
    Array.from({ length: 20 }, () => ({ size: 1 })),
  );
  const empty = checkLimits({ kind: "file", size: 0 }, []);

  assert.match(image.ok ? "" : image.reason, /10 MB/);
  assert.match(file.ok ? "" : file.reason, /25 MB/);
  assert.match(total.ok ? "" : total.reason, /50 MB/);
  assert.match(count.ok ? "" : count.reason, /20 files/);
  assert.match(empty.ok ? "" : empty.reason, /empty/);
});

test("sizes read in plain units", () => {
  assert.equal(formatBytes(900), "900 B");
  assert.equal(formatBytes(2048), "2 KB");
  assert.equal(formatBytes(3.5 * MIB), "3.5 MB");
});

const wide = { width: 4000, height: 3000 };

function blobOf(bytes: number): Blob {
  return new Blob([new Uint8Array(bytes)]);
}

test("a shrink starts at 2000 px and the first quality that fits wins", async () => {
  const tried: string[] = [];
  const result = await shrinkUnder(wide, 1000, async (size, quality) => {
    tried.push(`${size.width}x${size.height}@${quality}`);

    return blobOf(quality > 0.8 ? 2000 : 900);
  });

  assert.deepEqual(tried, ["2000x1500@0.92", "2000x1500@0.85", "2000x1500@0.78"]);
  assert.deepEqual(result?.size, { width: 2000, height: 1500 });
});

test("a shrink steps the edge down when no quality fits and gives up at the last step", async () => {
  const edges: number[] = [];
  const result = await shrinkUnder(wide, 1000, async (size) => {
    edges.push(size.width);

    return blobOf(5000);
  });

  assert.equal(result, null);
  assert.deepEqual([...new Set(edges)], [2000, 1500, 1100]);
  assert.equal(edges.length, 12);
});

test("a small image is never enlarged by a shrink", async () => {
  const result = await shrinkUnder({ width: 800, height: 600 }, 1000, async () => blobOf(10));

  assert.deepEqual(result?.size, { width: 800, height: 600 });
});
