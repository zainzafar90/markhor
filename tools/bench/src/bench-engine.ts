import { chromium, webkit, type Browser } from "playwright";

export type Engine = "chromium" | "webkit";

export const ENGINES: readonly Engine[] = ["chromium", "webkit"];

export const ENGINE_LABEL: Record<Engine, string> = { chromium: "Chrome", webkit: "WebKit" };

export type EngineBrowser = { engine: Engine; browser: Browser };

export type Outcome<T> = { ok: true; value: T } | { ok: false; error: string };

export type PerEngine<T> = Map<Engine, Outcome<T>>;

export function parseEngine(value: string): Engine {
  if (value === "chromium" || value === "webkit") {
    return value;
  }

  throw new Error(`unknown engine ${JSON.stringify(value)}; use chromium or webkit`);
}

/* dev commands: --engine webkit, else Chromium */
export function engineFlag(argv: readonly string[]): Engine {
  const at = argv.indexOf("--engine");

  return at === -1 ? "chromium" : parseEngine(argv[at + 1] ?? "");
}

export function engineOf(browser: Browser): Engine {
  return parseEngine(browser.browserType().name());
}

export function launch(engine: Engine): Promise<Browser> {
  return (engine === "chromium" ? chromium : webkit).launch({ headless: true });
}

/* at once; a failed launch closes the others */
export async function launchLanes(engines: readonly Engine[]): Promise<EngineBrowser[]> {
  const settled = await Promise.allSettled(
    engines.map(async (engine) => ({ engine, browser: await launch(engine) })),
  );
  const lanes = settled.flatMap((lane) => (lane.status === "fulfilled" ? [lane.value] : []));
  const failed = settled.find((lane) => lane.status === "rejected");

  if (failed !== undefined) {
    await closeLanes(lanes);
    throw failed.reason;
  }

  return lanes;
}

export async function closeLanes(lanes: readonly EngineBrowser[]): Promise<void> {
  await Promise.all(lanes.map(({ browser }) => browser.close()));
}

/* the one place engine order is set */
export function inRunOrder(lanes: readonly EngineBrowser[]): EngineBrowser[] {
  return ENGINES.flatMap((engine) => lanes.filter((lane) => lane.engine === engine));
}

/* a throw is that engine's outcome */
export async function eachEngine<T>(
  lanes: readonly EngineBrowser[],
  work: (browser: Browser, engine: Engine) => Promise<T>,
): Promise<PerEngine<T>> {
  const outcomes: PerEngine<T> = new Map();

  for (const lane of inRunOrder(lanes)) {
    console.log(`bench: on ${ENGINE_LABEL[lane.engine]}`);

    try {
      outcomes.set(lane.engine, { ok: true, value: await work(lane.browser, lane.engine) });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);

      console.error(`bench: ${ENGINE_LABEL[lane.engine]} run failed`, error);
      outcomes.set(lane.engine, { ok: false, error: message.split("\n")[0] ?? message });
    }
  }

  return outcomes;
}

export function sameForEveryEngine<T>(lanes: readonly EngineBrowser[], value: T): PerEngine<T> {
  return new Map(lanes.map(({ engine }) => [engine, { ok: true, value }]));
}

/* lanes whose group worked, for the next group */
export function okLanes(
  lanes: readonly EngineBrowser[],
  outcomes: PerEngine<unknown>,
): EngineBrowser[] {
  return lanes.filter((lane) => outcomes.get(lane.engine)?.ok === true);
}

export type Failure = { ok: false; error: string };

/* a missing part was skipped, not failed */
export function firstFailure(parts: readonly (Outcome<unknown> | undefined)[]): Failure {
  for (const part of parts) {
    if (part === undefined) {
      return { ok: false, error: "skipped after an earlier failure" };
    }

    if (!part.ok) {
      return part;
    }
  }

  return { ok: false, error: "no failure found" };
}

/* build number from the install path, e.g. webkit-2370 */
export function webkitBuild(): string {
  const found = /webkit-(\d+)/.exec(webkit.executablePath());

  return found?.[1] === undefined ? "unknown build" : `build v${found[1]}`;
}
