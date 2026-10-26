import { execFile } from "node:child_process";
import { randomBytes } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { crc32, deflateSync } from "node:zlib";

import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo } from "./bench-repo.ts";

const run = promisify(execFile);
const GIT_TIMEOUT_MS = 900_000;
const WIDE_FILES = 2_000;
const TEXT_FILES = 12;
const IMAGE_FILES = 10;
const PLAIN_FILES = 22_900;
const TEXT_BYTES = 1_040_000;
const IMAGE_WIDTH = 1_000;
const IMAGE_ROWS = 1_398;

export const WIDE_FOLDER = "a-wide";

export type TreeRepo = {
  dir: string;
  listed: number;
  wideFirst: string;
  texts: string[];
  images: string[];
};

function chunk(type: string, data: Buffer): Buffer {
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const head = Buffer.alloc(4);
  const tail = Buffer.alloc(4);

  head.writeUInt32BE(data.length);
  tail.writeUInt32BE(crc32(body));

  return Buffer.concat([head, body, tail]);
}

/* noise does not compress: about 4 MiB that a browser really decodes */
function noisePng(): Buffer {
  const header = Buffer.alloc(13);

  header.writeUInt32BE(IMAGE_WIDTH, 0);
  header.writeUInt32BE(IMAGE_ROWS, 4);
  header.set([8, 2, 0, 0, 0], 8);

  const rows = Array.from({ length: IMAGE_ROWS }, () =>
    Buffer.concat([Buffer.from([0]), randomBytes(IMAGE_WIDTH * 3)]),
  );

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(Buffer.concat(rows), { level: 0 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function sourceText(at: number): string {
  const lines: string[] = [];
  let bytes = 0;

  for (let line = 0; bytes < TEXT_BYTES; line += 1) {
    const text = `export const value_${at}_${line} = compute(item_${line}, ${at}); // handler\n`;

    lines.push(text);
    bytes += text.length;
  }

  return lines.join("");
}

const pad = (at: number, width: number): string => String(at).padStart(width, "0");

async function writeExtras(dir: string): Promise<Pick<TreeRepo, "wideFirst" | "texts" | "images">> {
  const png = noisePng();
  const texts = Array.from({ length: TEXT_FILES }, (_, at) => `docs/text-${pad(at, 2)}.ts`);
  const images = Array.from({ length: IMAGE_FILES }, (_, at) => `assets/img-${pad(at, 2)}.png`);

  await Promise.all(["docs", "assets", WIDE_FOLDER].map((name) => mkdir(join(dir, name))));
  await Promise.all([
    ...texts.map((path, at) => writeFile(join(dir, path), sourceText(at))),
    ...images.map((path) => writeFile(join(dir, path), png)),
    ...Array.from({ length: WIDE_FILES }, (_, at) =>
      writeFile(join(dir, WIDE_FOLDER, `f-${pad(at, 4)}.ts`), "export {};\n"),
    ),
  ]);

  return { wideFirst: `${WIDE_FOLDER}/f-0000.ts`, texts, images };
}

/* 25,000 listed files: the S12 repo cut down, plus the folders S31 opens */
export async function withTreeRepo<T>(use: (repo: TreeRepo) => Promise<T>): Promise<T> {
  return withDataDir(async (dir) => {
    console.log("bench: S31 writing the 25,000-file repo");
    await makeRepo(dir, PLAIN_FILES);

    const extras = await writeExtras(dir);

    await run("git", ["-C", dir, "add", "-A"], { timeout: GIT_TIMEOUT_MS });

    return use({
      dir,
      listed: PLAIN_FILES + WIDE_FILES + TEXT_FILES + IMAGE_FILES,
      ...extras,
    });
  });
}
