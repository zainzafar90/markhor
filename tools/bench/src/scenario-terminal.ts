import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import type { Artifacts } from "./bench-server.ts";
import type { TerminalSizes } from "./bench-sizes-terminal.ts";
import { repeat, sleep } from "./bench-stats.ts";
import { serverCpuMs } from "./bench-terminal-cpu.ts";
import { largestGapMs } from "./bench-terminal-events.ts";
import { attachViewer, windowShows, type Viewer } from "./bench-terminal-viewer.ts";
import type { TerminalMeasured } from "./bench-gates-terminal.ts";
import { withTerminalWorld, type Typer } from "./scenario-terminal-setup.ts";

const SETTLE_MS = 300;
const KEPT_PRINT_BYTES = 3_000_000;
const FLOOD_WAIT_MS = 120_000;
const RSS_EVERY_MS = 200;

export type TerminalRun = Omit<TerminalMeasured, "chunks" | "isolation">;

/* a printed line of x or y, then a sum only the shell can compute */
function printCommand(bytes: number, letter: string, marker: string): string {
  return `head -c ${bytes} /dev/zero | tr '\\0' ${letter}; echo ${marker}-$((11*11))\n`;
}

/* cat echoes each typed character through the tty at once */
async function echoTimes(viewer: Viewer, typer: Typer, samples: number): Promise<number[]> {
  await typer.send("cat\n");
  await sleep(SETTLE_MS);

  const times = await repeat(samples, async () => {
    const echoed = viewer.next((event) => event.kind === "output");
    const started = performance.now();

    await typer.send("x");

    return (await echoed).at - started;
  });

  await typer.send("\n\u0004");
  await typer.send("echo back-$((3+4))\n");
  await windowShows(viewer, "back-7\r\n");

  return times;
}

async function reattach(
  server: Parameters<typeof attachViewer>[0],
  id: string,
  viewer: Viewer,
  typer: Typer,
): Promise<TerminalRun["reattach"]> {
  await typer.send(printCommand(KEPT_PRINT_BYTES, "y", "kept"));
  await windowShows(viewer, "kept-121\r\n", FLOOD_WAIT_MS);

  const started = performance.now();
  const second = await attachViewer(server, id);
  const first = second.events[0] ?? (await second.next(() => true));

  second.close();

  if (first.kind !== "snapshot") {
    throw new Error(`a viewer with no resume point first got a ${first.kind}`);
  }

  return { firstSnapshotMs: first.at - started, snapshotBytes: first.length };
}

async function flood(
  server: Parameters<typeof attachViewer>[0],
  viewer: Viewer,
  typer: Typer,
  bytes: number,
  rssBeforeKib: number,
): Promise<TerminalRun["flood"]> {
  const sampler = sampleRssEvery(server.pid, RSS_EVERY_MS);
  const seen = viewer.events.length;
  const cpuBefore = await serverCpuMs(server.pid);
  const started = performance.now();

  await typer.send(printCommand(bytes, "x", "flood"));
  await windowShows(viewer, "flood-121\r\n", FLOOD_WAIT_MS);

  const ended = performance.now();
  const cpuMs = (await serverCpuMs(server.pid)) - cpuBefore;
  const arrivals = viewer.events.slice(seen).map((event) => event.at);
  const answered = await typer
    .send("echo after-$((8*8))\n")
    .then(() => windowShows(viewer, "after-64\r\n", 10_000))
    .then(
      () => true,
      () => false,
    );
  const rssAfter = await sampleRssKib(server.pid);

  return {
    bytes,
    seconds: (ended - started) / 1_000,
    cpuMs,
    rssBeforeKib,
    rssPeakKib: Math.max(rssAfter, ...sampler.stop()),
    maxGapMs: largestGapMs(arrivals),
    shellAnswersAfter: answered,
  };
}

async function idle(
  server: Parameters<typeof attachViewer>[0],
  id: string,
  seconds: number,
): Promise<TerminalRun["idle"]> {
  const viewer = await attachViewer(server, id);

  /* the first event is the empty snapshot */
  if (viewer.events.length === 0) {
    await viewer.next(() => true);
  }

  await sleep(SETTLE_MS);

  const cpuBefore = await serverCpuMs(server.pid);
  const seen = viewer.events.length;

  await sleep(seconds * 1_000);

  const cpu = (await serverCpuMs(server.pid)) - cpuBefore;
  const events = viewer.events.length - seen;

  viewer.close();

  return { seconds, cpuMs: cpu, events };
}

/* S41 server side: echo, reattach, flood and idle on a real release server */
export function runTerminal(artifacts: Artifacts, sizes: TerminalSizes): Promise<TerminalRun> {
  return withTerminalWorld(artifacts, async ({ server, open }) => {
    const rssBeforeKib = await sampleRssKib(server.pid);
    const { id, typer } = await open();
    const viewer = await attachViewer(server, id);

    console.log("bench: S41 terminal echo");

    const echoMs = await echoTimes(viewer, typer, sizes.echoSamples);

    console.log("bench: S41 terminal reattach and flood");

    const reattached = await reattach(server, id, viewer, typer);
    const flooded = await flood(server, viewer, typer, sizes.floodBytes, rssBeforeKib);

    viewer.close();

    console.log("bench: S41 terminal idle");

    const quiet = await open();
    const idled = await idle(server, quiet.id, sizes.idleSeconds);

    return { echoMs, reattach: reattached, flood: flooded, idle: idled };
  });
}
