import assert from "node:assert/strict";
import { test } from "node:test";

import type { LoadedImage } from "./file-image-loaded.ts";
import { imageSource } from "./file-image-source.ts";

const SVG_URL = "data:image/svg+xml;base64,PHN2Zy8+";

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

const svg: LoadedImage = { kind: "svg", type: "image/svg+xml", size: 6, url: SVG_URL };

test("an svg stays an opaque data url and never a same-origin blob url", () => {
  const urls = counting();
  const source = imageSource(svg, urls.make, () => {});

  assert.equal(source.url, SVG_URL);
  assert.equal(urls.made.length, 0);
});

test("a raster image keeps a blob url that is released with the view", () => {
  const urls = counting();
  const released: string[] = [];
  const blob = new Blob([new Uint8Array([1, 2, 3])], { type: "image/png" });
  const source = imageSource(
    { kind: "raster", type: "image/png", size: 3, blob },
    urls.make,
    (url) => released.push(url),
  );

  assert.equal(source.url, "blob:made-1");

  source.release();

  assert.deepEqual(released, ["blob:made-1"]);
});

test("releasing an svg source revokes nothing", () => {
  const released: string[] = [];
  const source = imageSource(
    svg,
    () => "blob:never",
    (url) => released.push(url),
  );

  source.release();

  assert.deepEqual(released, []);
});
