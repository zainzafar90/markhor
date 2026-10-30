import { costOf, priceFor, type PriceTable } from "./prices.ts";
import { addUsage, NO_USAGE, parseUsage, UNKNOWN_USAGE, type TokenUsage } from "./usage-shape.ts";
import { dataString, eventMs, type MarkhorEvent } from "./markhor-event.ts";

export type RunMetrics = {
  turns: number;
  approvals: number;
  questions: number;
  activeMs: number | null;
  spanMs: number | null;
  firstTextMs: number | null;
  usage: TokenUsage;
  unknownUsageRuns: number;
  legacyUsageRuns: number;
  costUsd: number | null;
  costLowerBoundUsd: number;
  models: string[];
};

type AgentRun = { model: string; harness: string; usage: TokenUsage | null; legacy: boolean };

function harnessOf(accepted: MarkhorEvent | undefined): string {
  const snapshot = accepted?.data["settings_snapshot"];

  if (typeof snapshot === "object" && snapshot !== null && "harness" in snapshot) {
    return String(snapshot.harness);
  }

  return "unknown";
}

function agentRuns(events: MarkhorEvent[]): Map<string, AgentRun> {
  const accepted = new Map(
    events
      .filter((event) => event.type === "command.accepted")
      .map((event) => [event.commandId, event]),
  );
  const runs = new Map<string, AgentRun>();

  for (const event of events) {
    if (event.type === "run.started" && event.runId !== null) {
      const harness = harnessOf(accepted.get(event.commandId));

      runs.set(event.runId, {
        model: dataString(event, "model") ?? "unknown",
        harness,
        usage: null,
        legacy: false,
      });
    }

    const run = event.runId === null ? undefined : runs.get(event.runId);

    if (event.type === "run.usage" && run !== undefined) {
      const parsed = parseUsage(event.data, run.harness);

      run.usage = addUsage(run.usage ?? NO_USAGE, parsed.usage);
      run.legacy ||= parsed.shape !== "explicit";
    }
  }

  return runs;
}

/* each turn: command accepted to its run's end */
function activeMs(events: MarkhorEvent[]): number | null {
  const acceptedAt = new Map<string, number>();
  let total = 0;
  let ended = 0;

  for (const event of events) {
    if (event.type === "command.accepted" && event.commandId !== null) {
      acceptedAt.set(event.commandId, eventMs(event));
    }

    const started = event.commandId === null ? undefined : acceptedAt.get(event.commandId);

    if (event.type === "run.ended" && started !== undefined) {
      total += eventMs(event) - started;
      ended += 1;
    }
  }

  return ended === 0 ? null : total;
}

function firstAt(events: MarkhorEvent[], type: string): number | null {
  const times = events.filter((event) => event.type === type).map(eventMs);

  return times.length === 0 ? null : Math.min(...times);
}

function lastAt(events: MarkhorEvent[], type: string): number | null {
  const times = events.filter((event) => event.type === type).map(eventMs);

  return times.length === 0 ? null : Math.max(...times);
}

function since(start: number | null, end: number | null): number | null {
  return start === null || end === null ? null : end - start;
}

/* events of every chat in the run tree */
export function runMetrics(chats: MarkhorEvent[][], prices: PriceTable): RunMetrics {
  const events = chats.flat().toSorted((left, right) => left.seq - right.seq);
  const runs = [...agentRuns(events).values()];
  const firstAccepted = firstAt(events, "command.accepted");
  let usage = NO_USAGE;
  let costUsd: number | null = 0;
  let costLowerBoundUsd = 0;

  for (const run of runs) {
    const runUsage = run.usage ?? UNKNOWN_USAGE;
    const cost = costOf(runUsage, priceFor(prices, run.model));

    usage = addUsage(usage, runUsage);
    costLowerBoundUsd += cost.lowerBoundUsd;
    costUsd = costUsd === null || cost.usd === null ? null : costUsd + cost.usd;
  }

  return {
    turns: runs.length,
    approvals: events.filter((event) => event.type === "run.approval_requested").length,
    questions: events.filter((event) => event.type === "run.question_asked").length,
    activeMs: activeMs(events),
    spanMs: since(firstAccepted, lastAt(events, "run.ended")),
    firstTextMs: since(firstAccepted, firstAt(events, "run.text")),
    usage,
    unknownUsageRuns: runs.filter((run) => run.usage === null).length,
    legacyUsageRuns: runs.filter((run) => run.legacy).length,
    costUsd,
    costLowerBoundUsd,
    models: [...new Set(runs.map((run) => run.model))].toSorted(),
  };
}
