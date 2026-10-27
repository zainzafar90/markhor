import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

/* literals only lazy code carries */
export const LAZY_MARKERS = [
  "the diagram engine did not start",
  "the drawing took longer than",
  "tml-sml-pad",
  "Load image from",
] as const;

/* entry chunk gzip bytes at main 581c2c5 */
export const FIRST_CHUNK_GZIP_BASELINE = 207_928;

const ENTRY = /<script[^>]*type="module"[^>]*\ssrc="\/([^"]+\.js)"/;

const PRELOAD = /<link[^>]*rel="modulepreload"[^>]*\shref="\/([^"]+\.js)"/g;

export type Leak = { file: string; marker: string };

export type FirstLoad = {
  files: string[];
  entryGzipBytes: number;
  totalGzipBytes: number;
  leaks: Leak[];
};

export function firstLoadFiles(html: string): string[] {
  const entry = ENTRY.exec(html)?.[1];

  if (entry === undefined) {
    throw new Error("the built index.html has no entry script");
  }

  const preloads = [...html.matchAll(PRELOAD)].map((match) => match[1] ?? "");

  return [entry, ...preloads.filter((file) => file !== "" && file !== entry)];
}

export function leakedMarkers(
  contents: Readonly<Record<string, string>>,
  markers: readonly string[] = LAZY_MARKERS,
): Leak[] {
  return Object.entries(contents).flatMap(([file, text]) =>
    markers.filter((marker) => text.includes(marker)).map((marker) => ({ file, marker })),
  );
}

export async function analyseFirstLoad(webDir: string): Promise<FirstLoad> {
  const files = firstLoadFiles(await readFile(join(webDir, "index.html"), "utf8"));
  const contents: Record<string, string> = {};

  for (const file of files) {
    contents[file] = await readFile(join(webDir, file), "utf8");
  }

  const sizes = files.map((file) => gzipSync(contents[file] ?? "").length);

  return {
    files,
    entryGzipBytes: sizes[0] ?? 0,
    totalGzipBytes: sizes.reduce((sum, size) => sum + size, 0),
    leaks: leakedMarkers(contents),
  };
}

export type LazyChunk = { file: string; bytes: number; gzipBytes: number };

const LAZY_FILE = /^(?:mermaid\.min|rich-[a-z.-]+)-[\w-]+\.js$|^markdown-parse\.worker-[\w-]+\.js$/;

export async function lazyChunks(webDir: string): Promise<LazyChunk[]> {
  const assets = join(webDir, "assets");
  const names = (await readdir(assets)).filter((name) => LAZY_FILE.test(name)).toSorted();

  return Promise.all(
    names.map(async (name) => {
      const text = await readFile(join(assets, name));

      return { file: name, bytes: text.length, gzipBytes: gzipSync(text).length };
    }),
  );
}
