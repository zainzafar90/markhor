import { parseEngine, type Engine } from "./bench-engine.ts";
import { enginesFor } from "./bench-engines-for.ts";
import { GROUPS, type Group } from "./bench-groups.ts";
import { LABEL, parseGroup } from "./bench-option-flags.ts";
import { PRS_FULL, PRS_QUICK, type PrsTraceSizes } from "./bench-sizes-prs.ts";
import { SCHEDULE_FULL, SCHEDULE_QUICK, type ScheduleSizes } from "./bench-sizes-schedule.ts";
import { REWIND_FULL, REWIND_QUICK, type RewindSizes } from "./bench-sizes-rewind.ts";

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
  checkpointSmallFiles: number;
  checkpointTurns: number;
  checkpointGrowthTurns: number;
  rewind: RewindSizes;
  /* S24 */
  selectionSamples: number;
  searchQueries: number;
  /* S31: samples per interaction */
  treeSamples: number;
  /* S33: warm 100-node draws */
  richDraws: number;
  dictationTakes: number;
  dictationSeconds: number;
  prs: PrsTraceSizes;
  schedule: ScheduleSizes;
  /* S58: prompt-and-reply turns in one chat */
  turns: number;
};

/* merge gate; others run on request */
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
  /* above the 5 warm chats; targets stay cold */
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
  rewind: REWIND_FULL,
  selectionSamples: 30,
  searchQueries: 20,
  treeSamples: 30,
  richDraws: 20,
  dictationTakes: 30,
  dictationSeconds: 6,
  prs: PRS_FULL,
  schedule: SCHEDULE_FULL,
  turns: 20,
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
  offlineSeconds: 11,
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
  rewind: REWIND_QUICK,
  selectionSamples: 12,
  searchQueries: 8,
  treeSamples: 10,
  richDraws: 8,
  dictationTakes: 10,
  dictationSeconds: 3,
  prs: PRS_QUICK,
  schedule: SCHEDULE_QUICK,
  turns: 3,
};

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
