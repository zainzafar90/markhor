import { defaultClientConditions, defineConfig } from "vite";

export default defineConfig({
  resolve: {
    /* markdown parsing runs in a worker without document */
    conditions: ["worker", ...defaultClientConditions],
  },
  server: {
    proxy: {
      "/v1": { target: "http://127.0.0.1:7420", changeOrigin: false },
    },
  },
});
