import { readFileSync } from "node:fs";

import { defaultClientConditions, defineConfig } from "vite";

const { version }: { version: string } = JSON.parse(
  readFileSync(new URL("./package.json", import.meta.url), "utf8"),
);

export default defineConfig({
  define: { MARKHOR_VERSION: JSON.stringify(version) },
  resolve: {
    /* markdown parsing runs in a worker without document */
    conditions: ["worker", ...defaultClientConditions],
  },
  build: {
    rolldownOptions: {
      input: { index: "index.html", "push-worker": "src/push/push-worker.ts" },
      output: {
        /* service workers need a fixed root URL */
        entryFileNames: (chunk) =>
          chunk.name === "push-worker" ? "push-worker.js" : "assets/[name]-[hash].js",
      },
    },
  },
  server: {
    proxy: {
      "/v1": { target: "http://127.0.0.1:7420", changeOrigin: false },
    },
  },
});
