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
  /* S28 streamed run length */
  activitySeconds: number;
  /* S23 */
  gitFiles: number;
  gitReads: number;
  gitRefreshes: number;
  gitActions: number;
  /* S19: the small repo, turns per repo, turns of the growth run */
  checkpointSmallFiles: number;
  checkpointTurns: number;
  checkpointGrowthTurns: number;
};

/* input (S9, S10) is Chromium only */
/* checkpoints (S19) needs no browser */
export const GROUPS = [
  "phase",
  "import",
  "composer",
  "input",
  "layout",
  "activity",
  "git",
  "checkpoints",
] as const;

export type Group = (typeof GROUPS)[number];

/* the merge gate; input, layout and activity run on request */
const DEFAULT_GROUPS: readonly Group[] = ["phase", "import", "composer"];

export type BenchOptions = {
  quick: boolean;
  groups: readonly Group[];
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
  activitySeconds: 30,
  gitFiles: 10_000,
  gitReads: 50,
  gitRefreshes: 10,
  gitActions: 20,
  checkpointSmallFiles: 10_000,
  checkpointTurns: 30,
  checkpointGrowthTurns: 100,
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
  activitySeconds: 12,
  gitReads: 20,
  gitRefreshes: 5,
  gitActions: 8,
  checkpointTurns: 12,
  checkpointGrowthTurns: 40,
};

const LABEL = /^[a-z0-9][a-z0-9-]{0,47}$/;

function parseGroup(value: string): Group {
  const group = GROUPS.find((name) => name === value);

  if (group === undefined) {
    throw new Error(`unknown group ${JSON.stringify(value)}; use ${GROUPS.join(", ")}`);
  }

  return group;
}

/* S9 and S10 drive Chromium only; S19 drives no browser, so one lane is enough */
function enginesFor(groups: readonly Group[], chosen: readonly Engine[] | null): readonly Engine[] {
  if (groups.every((group) => group === "checkpoints")) {
    return chosen ?? ["chromium"];
  }

  if (!groups.includes("input")) {
    return chosen ?? ENGINES;
  }

  if (chosen !== null && chosen.includes("webkit")) {
    throw new Error("--group input runs on Chromium only");
  }

  return ["chromium"];
}

export function parseOptions(argv: readonly string[]): BenchOptions {
  let quick = false;
  const picked: Group[] = [];
  let label: string | null = null;
  let engines: readonly Engine[] | null = null;

  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index] ?? "";

    if (arg === "--quick") {
      quick = true;
    } else if (arg === "--group") {
      picked.push(parseGroup(argv[index + 1] ?? ""));
      index += 1;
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
        `unknown flag ${arg}; use --quick, --group <${GROUPS.join("|")}>, ` +
          "--engine <chromium|webkit> and --label <name>",
      );
    }
  }

  const groups = picked.length === 0 ? DEFAULT_GROUPS : [...new Set(picked)];
  const kind = picked.length === 0 ? "full" : groups.join("-");
  const chosen = label ?? (quick ? "quick" : kind);

  if (!LABEL.test(chosen)) {
    throw new Error(`--label ${JSON.stringify(chosen)} must match ${LABEL}`);
  }

  return {
    quick,
    groups,
    label: chosen,
    engines: enginesFor(groups, engines),
    sizes: quick ? QUICK : FULL,
  };
}
