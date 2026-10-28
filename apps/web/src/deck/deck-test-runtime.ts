import { fileURLToPath } from "node:url";
import { resolve, dirname } from "node:path";

import { createServer } from "vite";

export async function deckTestRuntime(replacements: Record<string, string>): Promise<{
  load<T>(file: string): Promise<T>;
  close(): Promise<void>;
}> {
  const root = fileURLToPath(new URL("../../", import.meta.url));
  const mocks = new Map(
    Object.entries(replacements).map(([path, code]) => [
      path === "react" ? path : resolve(root, "src/deck", path),
      code,
    ]),
  );
  const server = await createServer({
    root,
    configFile: false,
    logLevel: "silent",
    server: { middlewareMode: true, watch: null, ws: false },
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: {
      noExternal: replacements.react ? [/^react$/] : [],
      external: ["react/jsx-runtime", "react/jsx-dev-runtime"],
    },
    plugins: [
      {
        name: "deck-test-fixtures",
        enforce: "pre",
        resolveId(source, importer) {
          const path =
            source === "react" ? source : resolve(importer ? dirname(importer) : root, source);

          return mocks.has(path) ? `\0deck-test:${path}` : null;
        },
        load(id) {
          return id.startsWith("\0deck-test:") ? mocks.get(id.slice(11)) : null;
        },
      },
    ],
  });

  return {
    load: async <T>(file: string): Promise<T> => {
      const path = file === "react" ? file : resolve(root, "src/deck", file);

      return (await server.ssrLoadModule(mocks.has(path) ? `\0deck-test:${path}` : path)) as T;
    },
    close: () => server.close(),
  };
}
