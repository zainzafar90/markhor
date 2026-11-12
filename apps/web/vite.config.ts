import { createHash } from "node:crypto";
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { brotliCompressSync, gzipSync } from "node:zlib";

import { defaultClientConditions, defineConfig, type Plugin } from "vite";

const { version }: { version: string } = JSON.parse(
  readFileSync(new URL("./package.json", import.meta.url), "utf8"),
);

const COMPRESSIBLE = /\.(js|css|html|svg|json|webmanifest)$/;
const MIN_BYTES = 1024;
/* the push worker must stay standalone */
const WORKER_MODULE =
  /src[\\/](push[\\/]push-(worker|click-route|notice-read)|offline[\\/]offline-(cache-worker|fetch-rule))\.ts/;

function listFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);

    return statSync(path).isDirectory() ? listFiles(path) : [path];
  });
}

const BUILD_STAMP = "__MARKHOR_BUILD__";
const PRECACHE_STAMP = /(["'`])__MARKHOR_PRECACHE__\1/;
const WORKER_FILE = "push-worker.js";

function precacheList(names: string[]): string {
  const assets = names.filter((name) => name.startsWith("assets/")).map((name) => `/${name}`);

  return JSON.stringify(["/", ...assets.sort()]);
}

/* worker bytes change whenever an asset does */
function stampWorker(): Plugin {
  return {
    name: "markhor-stamp-worker",
    apply: "build",
    generateBundle: {
      order: "post",
      handler(_options, bundle) {
        const worker = bundle[WORKER_FILE];

        if (worker?.type !== "chunk" || !worker.code.includes(BUILD_STAMP)) {
          throw new Error(`${WORKER_FILE} is missing its build stamp`);
        }

        if (!PRECACHE_STAMP.test(worker.code)) {
          throw new Error(`${WORKER_FILE} is missing its precache list`);
        }

        const names = Object.keys(bundle).filter((name) => name !== WORKER_FILE);
        const stamp = createHash("sha256").update(names.sort().join("\n")).digest("hex");

        worker.code = worker.code
          .replaceAll(BUILD_STAMP, stamp.slice(0, 16))
          .replace(PRECACHE_STAMP, precacheList(names));
      },
    },
  };
}

/* the Rust static handler serves these siblings */
function precompress(): Plugin {
  let outDir = "";

  return {
    name: "markhor-precompress",
    apply: "build",
    configResolved(config) {
      outDir = join(config.root, config.build.outDir);
    },
    closeBundle() {
      for (const path of listFiles(outDir).filter((file) => COMPRESSIBLE.test(file))) {
        const bytes = readFileSync(path);

        if (bytes.length < MIN_BYTES) continue;
        writeFileSync(`${path}.gz`, gzipSync(bytes, { level: 9 }));
        writeFileSync(`${path}.br`, brotliCompressSync(bytes));
      }
    },
  };
}

export default defineConfig({
  plugins: [stampWorker(), precompress()],
  define: {
    MARKHOR_VERSION: JSON.stringify(version),
    MARKHOR_BUILD: JSON.stringify(BUILD_STAMP),
    MARKHOR_PRECACHE: JSON.stringify("__MARKHOR_PRECACHE__"),
  },
  resolve: {
    /* markdown parsing runs in a worker without document */
    conditions: ["worker", ...defaultClientConditions],
  },
  build: {
    rolldownOptions: {
      input: { index: "index.html", "push-worker": "src/push/push-worker.ts" },
      output: {
        /* startup graph in two chunks, not 110 */
        codeSplitting: {
          groups: [
            { name: "vendor", tags: ["$initial"], test: /node_modules/, priority: 2 },
            {
              name: "startup",
              tags: ["$initial"],
              test: (id) => !WORKER_MODULE.test(id),
              priority: 1,
            },
          ],
        },
        /* service workers need a fixed root URL */
        entryFileNames: (chunk) =>
          chunk.name === "push-worker" ? WORKER_FILE : "assets/[name]-[hash].js",
      },
    },
  },
  server: {
    proxy: {
      "/v1": { target: "http://127.0.0.1:7420", changeOrigin: false },
    },
  },
});
