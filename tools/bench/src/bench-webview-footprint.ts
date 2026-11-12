import { join, resolve } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import type { Sizes } from "./bench-options.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { buildHost } from "./bench-wkwebview-host.ts";
import { runWebviewStream, type WebviewStream } from "./bench-wkwebview-stream.ts";

const SOURCE = resolve(import.meta.dirname, "../wkwebview/wkwebview-host.swift");

/* the WebKit footprint gates read the real system WKWebView or nothing */
export type WebviewOutcome =
  | { kind: "measured"; stream: WebviewStream }
  | { kind: "unmeasurable"; why: string };

export async function measureWebviewFootprint(
  server: MarkhorServer,
  sizes: Sizes,
): Promise<WebviewOutcome> {
  if (process.platform !== "darwin") {
    return { kind: "unmeasurable", why: `no system WKWebView on ${process.platform}` };
  }

  console.log(`bench: S3-S4 footprint in the system WKWebView for ${sizes.streamSeconds} s`);

  return withDataDir(async (dir) => {
    const binary = await buildHost(SOURCE, join(REPO_ROOT, "target/bench"));

    return { kind: "measured", stream: await runWebviewStream(binary, dir, server, sizes) };
  });
}
