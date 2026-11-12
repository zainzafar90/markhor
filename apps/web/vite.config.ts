import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { brotliCompressSync, gzipSync } from "node:zlib";

import { defaultClientConditions, defineConfig, type Plugin, type Rollup } from "vite";

import { type BuildFile, offlineBuildKey } from "./src/offline/offline-build-key.ts";

const { version }: { version: string } = JSON.parse(
  readFileSync(new URL("./package.json", import.meta.url), "utf8"),
);

const COMPRESSIBLE = /\.(js|css|html|svg|json|webmanifest)$/;
const MIN_BYTES = 1024;
/* the push worker must stay standalone */
const WORKER_MODULE =
  /src[\\/](push[\\/]push-(worker|click-route|notice-read)|offline[\\/]offline-(cache-worker|fetch-rule|precache))\.ts/;

function listFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);

    return statSync(path).isDirectory() ? listFiles(path) : [path];
  });
}

const BUILD_STAMP = "__MARKHOR_BUILD__";
const PRECACHE_STAMP = /(["'`])__MARKHOR_PRECACHE__\1/;
const WORKER_FILE = "push-worker.js";
const SHELL_FILE = "index.html";

/* the page itself renders only these public files */
function publicSvgs(publicDir: string): string[] {
  return readdirSync(publicDir)
    .filter((name) => name.endsWith(".svg"))
    .map((name) => `/${name}`);
}

function precacheList(names: string[], svgs: string[]): string {
  const assets = names.filter((name) => name.startsWith("assets/")).map((name) => `/${name}`);

  return JSON.stringify(["/", ...svgs, ...assets.sort()]);
}

function buildStamp(bundle: Rollup.OutputBundle, publicDir: string, svgs: string[]): string {
  const files: BuildFile[] = Object.values(bundle).map((file) => ({
    name: file.fileName,
    bytes: file.type === "chunk" ? file.code : file.source,
  }));

  return offlineBuildKey([
    ...files,
    ...svgs.map((svg) => ({ name: svg, bytes: readFileSync(join(publicDir, svg)) })),
  ]);
}

/* the worker checks its shell carries this */
function stampShell(bundle: Rollup.OutputBundle, stamp: string): void {
  const shell = bundle[SHELL_FILE];

  if (shell?.type !== "asset" || typeof shell.source !== "string") {
    throw new Error(`${SHELL_FILE} is missing from the bundle`);
  }

  if (!shell.source.includes(BUILD_STAMP)) {
    throw new Error(`${SHELL_FILE} is missing its build stamp`);
  }

  shell.source = shell.source.replaceAll(BUILD_STAMP, stamp);
}

function stampWorker(): Plugin {
  let publicDir = "";

  return {
    name: "markhor-stamp-worker",
    apply: "build",
    configResolved(config) {
      publicDir = config.publicDir;
    },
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
        const svgs = publicSvgs(publicDir);
        const stamp = buildStamp(bundle, publicDir, svgs);

        stampShell(bundle, stamp);
        worker.code = worker.code
          .replaceAll(BUILD_STAMP, stamp)
          .replace(PRECACHE_STAMP, precacheList(names, svgs));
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
