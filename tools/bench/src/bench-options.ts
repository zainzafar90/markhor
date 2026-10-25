import { ENGINES, parseEngine, type Engine } from "./bench-engine.ts";

export type Sizes = {
  messages: number;
  switches: number;
  scrollBlocks: number;
  scrollSeconds: number;
  sessions: number;
  tokensPerSecond: number;
  streamSeconds: number;
  warmupSeconds: number;
  cycles: number;
  offlineAtSeconds: number;
  offlineSeconds: number;
  coldOpens: number;
  preloadChats: number;
  preloadMessages: number;
  preloadSwitches: number;
  hoverDwellMs: number;
  /* S11 typing chat; S12 repo */
  composerMessages: number;
  keystrokes: number;
  mentionFiles: number;
  mentionQueries: number;
  coldMentions: number;
  findSamples: number;
  stripRuns: number;
  findStreamSeconds: number;
};

/* composerOnly: S11 and S12 alone */
export type BenchOptions = {
  quick: boolean;
  composerOnly: boolean;
  label: string;
  /* both by default: the gate needs the ratio */
  engines: readonly Engine[];
  sizes: Sizes;
};

/* the spec's run; quick only shortens it */
const FULL: Sizes = {
  messages: 50_000,
  switches: 100,
  scrollBlocks: 2_000,
  scrollSeconds: 30,
  sessions: 5,
  tokensPerSecond: 80,
  streamSeconds: 300,
  warmupSeconds: 20,
  cycles: 100,
  offlineAtSeconds: 60,
  offlineSeconds: 60,
  coldOpens: 5,
  /* more than the 5 warm chats, so each target is cold */
  preloadChats: 7,
  preloadMessages: 2_000,
  preloadSwitches: 50,
  hoverDwellMs: 300,
  composerMessages: 2_100,
  keystrokes: 100,
  mentionFiles: 100_000,
  mentionQueries: 50,
  coldMentions: 3,
  findSamples: 20,
  stripRuns: 10,
  findStreamSeconds: 30,
};

const QUICK: Sizes = {
  ...FULL,
  switches: 20,
  scrollBlocks: 500,
  scrollSeconds: 10,
  streamSeconds: 60,
  warmupSeconds: 10,
  cycles: 10,
  offlineAtSeconds: 20,
  offlineSeconds: 15,
  coldOpens: 3,
  preloadSwitches: 14,
  findSamples: 8,
  stripRuns: 4,
  findStreamSeconds: 10,
};

const LABEL = /^[a-z0-9][a-z0-9-]{0,47}$/;

export function parseOptions(argv: readonly string[]): BenchOptions {
  let quick = false;
  let composerOnly = false;
  let label: string | null = null;
  let engines: readonly Engine[] = ENGINES;

  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index] ?? "";

    if (arg === "--quick") {
      quick = true;
    } else if (arg === "--composer") {
      composerOnly = true;
    } else if (arg === "--label") {
      label = argv[index + 1] ?? "";
      index += 1;
    } else if (arg.startsWith("--label=")) {
      label = arg.slice("--label=".length);
    } else if (arg === "--engine") {
      engines = [parseEngine(argv[index + 1] ?? "")];
      index += 1;
    } else if (arg !== "--") {
      throw new Error(
        `unknown flag ${arg}; use --quick, --composer, --engine <chromium|webkit> and --label <name>`,
      );
    }
  }

  const kind = composerOnly ? "composer" : "full";
  const chosen = label ?? (quick ? "quick" : kind);

  if (!LABEL.test(chosen)) {
    throw new Error(`--label ${JSON.stringify(chosen)} must match ${LABEL}`);
  }

  return { quick, composerOnly, label: chosen, engines, sizes: quick ? QUICK : FULL };
}
