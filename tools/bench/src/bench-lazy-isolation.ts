import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

import { check, once, type Gate } from "./bench-gate-builders.ts";
import { isChunkOf } from "./bench-gate-counts.ts";
import { firstLoadFiles, leakedMarkers, type Leak } from "./bench-rich-bundle.ts";

/* leaks: lazy strings in the first load; unseen: markers the lazy chunk no longer has */
export type Isolation = { leaks: Leak[]; unseen: string[] };

export function isolationOf(
  firstLoad: Readonly<Record<string, string>>,
  lazy: Readonly<Record<string, string>>,
  markers: readonly string[],
): Isolation {
  const lazyText = Object.values(lazy);

  return {
    leaks: leakedMarkers(firstLoad, markers),
    unseen: markers.filter((marker) => !lazyText.some((text) => text.includes(marker))),
  };
}

async function readAll(dir: string, files: readonly string[]): Promise<Record<string, string>> {
  const entries = await Promise.all(
    files.map(async (file) => [file, await readFile(join(dir, file), "utf8")] as const),
  );

  return Object.fromEntries(entries);
}

/* the built page against one lazy feature; a missing chunk is an error */
export async function readIsolation(
  prefix: string,
  webDir: string,
  markers: readonly string[],
): Promise<Isolation> {
  const html = await readFile(join(webDir, "index.html"), "utf8");
  const lazyNames = (await readdir(join(webDir, "assets"))).filter((name) =>
    isChunkOf(prefix, name),
  );

  if (lazyNames.length === 0) {
    throw new Error(
      `no ${prefix} chunk in the web build; the isolation gate would pass on nothing`,
    );
  }

  return isolationOf(
    await readAll(webDir, firstLoadFiles(html)),
    await readAll(join(webDir, "assets"), lazyNames),
    markers,
  );
}

export function isolationVerdict(isolation: Isolation): { ok: boolean; said: string } {
  const said = [
    ...isolation.leaks.map((leak) => `"${leak.marker}" in ${leak.file}`),
    ...isolation.unseen.map((marker) => `"${marker}" not in the lazy chunk`),
  ].join("; ");

  return { ok: said === "", said };
}

/* a lazy feature must stay out of the first load; server-once when the scenario is server side */
export function isolationGate(
  scenario: string,
  name: string,
  good: string,
  isolation: Isolation,
  kind: "check" | "server-once" = "check",
): Gate {
  const { ok, said } = isolationVerdict(isolation);

  if (kind === "check") {
    return check(scenario, name, ok, good, said);
  }

  return once(scenario, name, good, ok ? good : said, ok ? 1 : 0, ok);
}
