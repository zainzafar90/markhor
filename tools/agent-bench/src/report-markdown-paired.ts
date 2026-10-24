import type { Comparison } from "./report-compare.ts";
import { interval, points, table } from "./report-table.ts";

function size(item: Comparison): string {
  const tasks = item.acceptedDelta?.tasks ?? 0;

  return `${item.pairs} pairs / ${tasks} tasks (${item.costUnknownPairs} cost unknown)`;
}

function primaryLine(item: Comparison): string[] {
  return [
    `${item.arm} vs ${item.baseline}`,
    size(item),
    interval(item.costPerAccepted),
    interval(item.spend),
    interval(item.time),
    `${points(item.acceptedDelta)}: ${item.quality}`,
    item.margin,
    `**${item.verdict}**: ${item.why}`,
  ];
}

function secondaryLine(item: Comparison): string[] {
  return [`${item.arm} vs ${item.baseline}`, interval(item.logCost), interval(item.logTime)];
}

export function pairedSection(comparisons: Comparison[]): string[] {
  return [
    "## Paired against the single-agent baselines",
    "",
    "**The pilot never promotes an arm.** It can only stop one: an arm stops when its cost per accepted " +
      "change is above 0.95x a baseline's and its active time above 0.85x. `review` is descriptive only: " +
      '10 tasks cannot judge it. "Margin" says whether the 95% interval already shows the promotion ' +
      "margin (upper bound ≤ 0.70 for cost per accepted, or ≤ 0.70 for time with spend ≤ 1.25, and an " +
      "acceptance-rate difference whose lower bound is ≥ 0); it is information for the full run, not a " +
      'promotion. Any interval that includes a quality loss is "not proven".',
    "",
    table(
      [
        "Comparison",
        "Pairs",
        "Cost per accepted ratio (95% CI)",
        "Spend ratio (95% CI)",
        "Active time ratio (95% CI)",
        "Accepted rate difference (95% CI)",
        "Margin",
        "Pilot verdict",
      ],
      comparisons.map(primaryLine),
    ),
    "",
    "Secondary view, geometric mean of per-pair ratios (pairs with zero or unknown values left out):",
    "",
    table(
      ["Comparison", "Cost ratio (95% CI)", "Active time ratio (95% CI)"],
      comparisons.map(secondaryLine),
    ),
  ];
}
