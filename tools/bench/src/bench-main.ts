import { agentsRun } from "./bench-agents.ts";
import { checkpointsRun } from "./bench-checkpoints.ts";
import { dictationRun } from "./bench-dictation.ts";
import { replyCommentsRun } from "./bench-reply-comments.ts";
import { fileEditorRun } from "./bench-file-editor.ts";
import { fileTreeRun } from "./bench-file-tree.ts";
import { richRepliesRun } from "./bench-rich-replies.ts";
import { turnDiffsRun } from "./bench-turn-diffs.ts";
import { activityRun } from "./bench-activity.ts";
import { composerRun, type Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { exitCodeOf } from "./bench-exit-code.ts";
import { compareGroups } from "./bench-engine-runs.ts";
import {
  closeLanes,
  launchLanes,
  webkitBuild,
  type Engine,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import { REPO_ROOT, runMain } from "./bench-entry.ts";
import { seedGroups, type GroupContext } from "./bench-group-context.ts";
import { gitRun } from "./bench-git.ts";
import { importRun } from "./bench-import.ts";
import { inputRun } from "./bench-input.ts";
import { layoutRun } from "./bench-layout.ts";
import { machineInfo } from "./bench-machine.ts";
import { isWebGroup, type Group, type WebGroup } from "./bench-groups.ts";
import { parseOptions } from "./bench-options.ts";
import { logRows, writeReport } from "./bench-report.ts";
import { isWebOnly, mainWebOnly } from "./bench-web-main.ts";
import { projectSearchRun } from "./bench-project-search.ts";
import { prReviewRun } from "./bench-pr-review.ts";
import { previewRun } from "./bench-preview.ts";
import { prsRun } from "./bench-prs.ts";
import { phaseRuns } from "./bench-run-phase.ts";
import { rewindRun } from "./bench-rewind.ts";
import { fanOutRun } from "./bench-fan-out.ts";
import { acpRun } from "./bench-acp.ts";
import { mcpRun } from "./bench-mcp.ts";
import { accountsRun } from "./bench-accounts.ts";
import { handoffRun } from "./bench-handoff.ts";
import { moveRun } from "./bench-move.ts";
import { shareRun } from "./bench-share.ts";
import { scheduleRun } from "./bench-schedule.ts";
import { terminalRun } from "./bench-terminal.ts";
import { turnsRun } from "./bench-turns.ts";
import { voiceRun } from "./bench-voice.ts";
import { findArtifacts, withServer } from "./bench-server.ts";

const GROUP_RUNS: Record<
  Exclude<Group, WebGroup>,
  (context: GroupContext) => Promise<PerEngine<Run>>
> = {
  phase: phaseRuns,
  import: importRun,
  composer: composerRun,
  input: inputRun,
  layout: layoutRun,
  checkpoints: checkpointsRun,
  rewind: rewindRun,
  "project-search": projectSearchRun,
  "turn-diffs": turnDiffsRun,
  "reply-comments": replyCommentsRun,
  "rich-replies": richRepliesRun,
  "file-tree": fileTreeRun,
  "file-editor": fileEditorRun,
  dictation: dictationRun,
  activity: activityRun,
  git: gitRun,
  prs: prsRun,
  "pr-review": prReviewRun,
  schedule: scheduleRun,
  terminal: terminalRun,
  "fan-out": fanOutRun,
  voice: voiceRun,
  agents: agentsRun,
  preview: previewRun,
  mcp: mcpRun,
  share: shareRun,
  handoff: handoffRun,
  accounts: accountsRun,
  move: moveRun,
  acp: acpRun,
  turns: turnsRun,
};

function versionOf(lanes: readonly EngineBrowser[], engine: Engine): string | null {
  const lane = lanes.find((candidate) => candidate.engine === engine);

  if (lane === undefined) {
    return null;
  }

  const version = lane.browser.version();

  return engine === "webkit" ? `${version} (${webkitBuild()})` : version;
}

async function runGroups(
  groups: readonly Group[],
  context: GroupContext,
): Promise<PerEngine<Run>[]> {
  const runs: PerEngine<Run>[] = [];

  for (const group of groups) {
    if (!isWebGroup(group)) {
      runs.push(await GROUP_RUNS[group](context));
    }
  }

  return runs;
}

async function main(root: string): Promise<number> {
  const options = parseOptions(process.argv.slice(2));

  if (isWebOnly(options.groups)) {
    return mainWebOnly(options);
  }

  const artifacts = findArtifacts(REPO_ROOT);
  const startedAt = new Date();
  const seeds = await seedGroups(artifacts, root, options.groups, options.sizes);
  const lanes = await launchLanes(options.engines);

  try {
    const machine = await machineInfo(
      { chromium: versionOf(lanes, "chromium"), webkit: versionOf(lanes, "webkit") },
      REPO_ROOT,
    );
    const runs = await withServer(artifacts, (live) =>
      runGroups(options.groups, {
        lanes,
        artifacts,
        sizes: options.sizes,
        quick: options.quick,
        seeds,
        live,
      }),
    );
    const compared = compareGroups(options.engines, runs);
    const rows = compared.rows;
    const report = { startedAt, options, machine, ...compared };
    const written = await writeReport(REPO_ROOT, report);

    logRows(rows);

    console.log(`bench: wrote ${written.join(" and ")}`);

    return exitCodeOf(compared);
  } finally {
    await closeLanes(lanes);
  }
}

runMain("bench", () => withDataDir(main));
