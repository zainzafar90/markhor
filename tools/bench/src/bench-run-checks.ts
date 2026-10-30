import type { Engine, EngineBrowser } from "./bench-engine.ts";
import type { Gate } from "./bench-gate-builders.ts";
import { engineCheckGates } from "./bench-gates-engine-checks.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { runCrashReopen } from "./scenario-engine-crash.ts";
import { runFeatureCheck, runMixedPair } from "./scenario-engine-checks.ts";

function liveBrowser(lanes: readonly EngineBrowser[], engine: Engine) {
  return lanes.find((lane) => lane.engine === engine)?.browser;
}

/* B8 on the seeded server; a throw is a failed row */
export async function webkitChecks(
  lanes: readonly EngineBrowser[],
  server: MarkhorServer,
  bigChat: string,
): Promise<Gate[]> {
  const webkit = liveBrowser(lanes, "webkit");
  const chrome = liveBrowser(lanes, "chromium");

  if (webkit === undefined) {
    return [];
  }

  try {
    console.log("bench: B8 WebKit checks");

    return engineCheckGates({
      features: await runFeatureCheck(webkit),
      crash: await runCrashReopen(webkit, server, bigChat),
      mixed: chrome === undefined ? null : await runMixedPair(chrome, webkit, server),
    });
  } catch (error) {
    console.error("bench: B8 WebKit checks failed", error);

    const why = error instanceof Error ? error.message.split("\n")[0] : String(error);

    return [
      {
        scenario: "B8",
        name: "WebKit checks",
        target: "run",
        measured: `not measured: ${why}`,
        value: Number.NaN,
        kind: "check",
        pass: false,
      },
    ];
  }
}
