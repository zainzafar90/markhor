import type { ArmRow, Report } from "./report-build.ts";
import { pairedSection } from "./report-markdown-paired.ts";
import type { RunRow } from "./report-row.ts";
import { num, table, usd } from "./report-table.ts";

function armLine(row: ArmRow): string[] {
  return [
    row.arm,
    `${row.accepted} / ${row.graded}`,
    String(row.infraFailed),
    String(row.capped),
    num(row.medianActiveMin, 1),
    num(row.medianFirstTextS, 1),
    usd(row.costUsd),
    usd(row.costLowerBoundUsd),
    usd(row.costPerAcceptedUsd),
    `${row.unknownUsageRuns} / ${row.legacyUsageRuns}`,
    num(row.meanTurns, 1),
    `${row.approvals} / ${row.questions}`,
  ];
}

function runLine(row: RunRow): string[] {
  let result = row.stage;

  if (row.accepted !== null) {
    result = row.accepted ? "accepted" : (row.rejectReason ?? "rejected");
  }

  return [
    row.task,
    row.arm,
    String(row.repeat),
    String(row.attempt),
    `${result}${row.capped ? " (capped)" : ""}`,
    num(row.metrics.activeMs === null ? null : row.metrics.activeMs / 60_000, 1),
    usd(row.metrics.costUsd),
    row.metrics.models.join(", ") || "none",
    row.subagentsAccepted.map((value) => (value === null ? "?" : String(value))).join(", "),
    row.infraError?.slice(0, 120).replaceAll("|", "/") ?? "",
  ];
}

const METHOD = [
  "- Every run opens the task's project through `POST /v1/projects/open`, works in its own worktree chat, and " +
    "is graded in a fresh clone of the task's base commit: setup, the run's patch, the held-out tests, then the " +
    "test command. Setup failures are infrastructure failures; a patch that does not apply or failing tests are " +
    "rejections.",
  "- Time is active time: for each turn, command accepted to that run's end, summed over the run tree. Setup and " +
    "grading are left out. Cost sums every `run.usage` in the tree at the dated prices in `prices.json`; any " +
    "unknown token count or price makes the cost unknown, and the lower bound counts the known part only.",
  "- Pairs are graded runs of the arm and a baseline on the same task and repeat. The primary statistics are " +
    "ratios of sums over the pairs: cost per accepted change (all runs' cost, failures included, over accepted " +
    "changes), spend, and active time; plus the difference in acceptance rate. 95% intervals come from a " +
    "bootstrap that resamples tasks, keeping a task's repeats together (repeats are not independent tasks). " +
    "Geometric means of per-pair ratios are a secondary view only.",
  "- The pilot never promotes; it can only stop an arm (cost per accepted ratio > 0.95 and time ratio > 0.85). " +
    "Promotion needs the full run and the rule in `docs/research/2026-10-25-orchestration-decision.md`, with " +
    "the margin proven by the interval's upper bound and no quality loss inside the interval.",
  "- `review` reviews the `single-claude` run of the same task and repeat, then gives that chat one fix turn.",
];

export function renderMarkdown(report: Report): string {
  return [
    `# Orchestration pilot: ${report.plan}`,
    "",
    `Built from ${report.runs.length} runs (latest update ${report.latestUpdate ?? "none"}), prices dated ` +
      `${report.priceDate}, bootstrap seed ${report.seed}. Written by \`tools/agent-bench\` from its stored runs.`,
    "",
    "## Arms",
    "",
    table(
      [
        "Arm",
        "Accepted",
        "Infra failed",
        "Capped",
        "Median active min",
        "Median first text s",
        "Cost",
        "Cost lower bound",
        "Cost per accepted",
        "Unknown / legacy usage runs",
        "Mean turns",
        "Approvals / questions",
      ],
      report.arms.map(armLine),
    ),
    "",
    ...pairedSection(report.comparisons),
    "",
    "## Runs",
    "",
    table(
      [
        "Task",
        "Arm",
        "Repeat",
        "Attempt",
        "Result",
        "Active min",
        "Cost",
        "Models",
        "Sub-agents off accepted",
        "Infra error",
      ],
      report.runs.map(runLine),
    ),
    "",
    "## Method",
    "",
    ...METHOD,
    "",
  ].join("\n");
}
