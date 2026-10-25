import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { REPO_ROOT, runMain } from "./bench-entry.ts";
import { machineInfo } from "./bench-machine.ts";
import { parseOptions } from "./bench-options.ts";
import { table } from "./bench-report-engines.ts";
import { findArtifacts, seedHistory, withServer, type ZenroServer } from "./bench-server.ts";
import { buildHost } from "./bench-wkwebview-host.ts";
import { measureWebview } from "./bench-wkwebview-measure.ts";

const SOURCE = resolve(import.meta.dirname, "../wkwebview/wkwebview-host.swift");

/* B7: manual, never blocks a merge */
async function main(): Promise<number> {
  const options = parseOptions(process.argv.slice(2).filter((arg) => arg !== "--wkwebview"));
  const sizes = options.sizes;
  const artifacts = findArtifacts(REPO_ROOT);

  return withDataDir(async (dir) => {
    console.log("bench: compiling the WKWebView host");

    const binary = await buildHost(SOURCE, dir);
    const rows = await withDataDir(async (data) => {
      console.log(`bench: seeding 2 chats x ${sizes.messages} messages`);

      const [first = "", second = ""] = await seedHistory(artifacts, data, sizes.messages, 2);
      const measure = (server: ZenroServer) =>
        measureWebview(binary, dir, server, [first, second], sizes.coldOpens, sizes.switches);

      return withServer(artifacts, measure, data);
    });
    const machine = await machineInfo({ chromium: null, webkit: null }, REPO_ROOT);
    const markdown = [
      `# Zenro WKWebView run: ${options.label}`,
      "",
      `Run ${new Date().toISOString()} on commit \`${machine.commit}\`, ${machine.os}, ${machine.chip}. ` +
        "System WKWebView (the engine Tauri uses), a real window. **Non-blocking:** manual, never gates a merge.",
      "iOS Simulator Safari: not run (no way to drive its page without Web Inspector automation).",
      "",
      table(
        ["Scenario", "What", "Target", "WKWebView", "Within target"],
        rows.map((one) => [
          one.scenario,
          one.name,
          one.target,
          one.measured,
          one.pass ? "yes" : "no",
        ]),
      ),
      "",
    ].join("\n");
    const path = join(
      REPO_ROOT,
      "docs/perf",
      `${new Date().toISOString().slice(0, 10)}-${options.label}-wkwebview.md`,
    );

    await mkdir(join(REPO_ROOT, "docs/perf"), { recursive: true });
    await writeFile(path, markdown);
    console.log(markdown);
    console.log(`bench: wrote ${path}`);

    return 0;
  });
}

runMain("bench-wkwebview", main);
