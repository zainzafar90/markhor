import assert from "node:assert/strict";
import { test } from "node:test";

import { imageSource } from "./file-image-source.ts";

const SVG = '<svg xmlns="http://www.w3.org/2000/svg"><script>steal()</script></svg>';

function counting(): { make(blob: Blob): string; made: Blob[] } {
  const made: Blob[] = [];

  return {
    made,
    make: (blob) => {
      made.push(blob);

      return `blob:made-${made.length}`;
    },
  };
}

test("an svg becomes an opaque data url and never a same-origin blob url", async () => {
  const urls = counting();
  const source = await imageSource(new Blob([SVG], { type: "image/svg+xml" }), urls.make, () => {});

  assert.ok(source.url.startsWith("data:image/svg+xml;base64,"));
  assert.equal(urls.made.length, 0);
  assert.equal(Buffer.from(source.url.split(",")[1] ?? "", "base64").toString(), SVG);
});

test("a raster image keeps a blob url that is released with the view", async () => {
  const urls = counting();
  const released: string[] = [];
  const source = await imageSource(
    new Blob([new Uint8Array([1, 2, 3])], { type: "image/png" }),
    urls.make,
    (url) => released.push(url),
  );

  assert.equal(source.url, "blob:made-1");

  source.release();

  assert.deepEqual(released, ["blob:made-1"]);
});

test("releasing an svg source revokes nothing", async () => {
  const released: string[] = [];
  const source = await imageSource(
    new Blob([SVG], { type: "image/svg+xml" }),
    () => "blob:never",
    (url) => released.push(url),
  );

  source.release();

  assert.deepEqual(released, []);
});
