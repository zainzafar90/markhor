import { max, percentile } from "./bench-stats.ts";

export type GateKind =
  | "plain"
  | "timing"
  | "heap"
  | "long-tasks"
  | "trace"
  | "trace-gaps"
  | "server"
  | "server-once"
  | "server-equal"
  | "footprint"
  | "check";

export type Gate = {
  scenario: string;
  name: string;
  target: string;
  measured: string;
  /* the gated number; the WebKit ratio divides these */
  value: number;
  kind: GateKind;
  pass: boolean;
  /* same unit as value; enables the 5% grace */
  limit?: number;
};

export const KIB = 1024;
export const MIB = KIB * KIB;
export const RSS_LIMIT_MIB = 250;

export function ms(value: number): string {
  return `${value.toFixed(1)} ms`;
}

export function mib(bytes: number): string {
  return `${(bytes / MIB).toFixed(1)} MiB`;
}

export function kib(bytes: number): string {
  return `${(bytes / KIB).toFixed(1)} KiB`;
}

export function atMost(value: number, limit: number): boolean {
  return Number.isFinite(value) && value <= limit;
}

/* JS heap bytes against a MiB limit */
export function heap(scenario: string, name: string, bytes: number, limitMib: number): Gate {
  const amount = bytes / MIB;

  return {
    scenario,
    name,
    target: `≤ ${limitMib} MiB`,
    measured: mib(bytes),
    value: amount,
    kind: "heap",
    pass: atMost(amount, limitMib),
    limit: limitMib,
  };
}

/* one ms value against a ms limit */
export function timing(
  scenario: string,
  name: string,
  value: number,
  limit: number,
  detail: string | null = null,
): Gate {
  return {
    scenario,
    name,
    target: `≤ ${limit} ms`,
    measured: detail === null ? ms(value) : `${ms(value)} ${detail}`,
    value,
    kind: "timing",
    pass: atMost(value, limit),
    limit,
  };
}

export function within(
  scenario: string,
  name: string,
  samples: readonly number[],
  limit: number,
): Gate {
  const p95 = percentile(samples, 0.95);

  return timing(scenario, name, p95, limit, `(${samples.length} samples)`);
}

export function worstWithin(
  scenario: string,
  name: string,
  samples: readonly number[],
  limit: number,
): Gate {
  return timing(scenario, name, max(samples), limit, `(${samples.length} runs)`);
}

export function noLongTasks(
  scenario: string,
  name: string,
  tasks: readonly { duration: number }[],
  target = "none",
): Gate {
  const longest = max(tasks.map((task) => task.duration));

  return {
    scenario,
    name,
    target,
    measured: tasks.length === 0 ? "none" : `${tasks.length}, longest ${ms(longest)}`,
    value: tasks.length,
    kind: "long-tasks",
    pass: tasks.length === 0,
  };
}

export function check(
  scenario: string,
  name: string,
  ok: boolean,
  good: string,
  bad: string,
): Gate {
  return {
    scenario,
    name,
    target: good,
    measured: ok ? good : bad,
    value: ok ? 1 : 0,
    kind: "check",
    pass: ok,
  };
}

/* server-only row: judged once for both engines */
export function once(
  scenario: string,
  name: string,
  target: string,
  measured: string,
  value: number,
  pass: boolean,
): Gate {
  return { scenario, name, target, measured, value, kind: "server-once", pass };
}

/* unit names what was sampled */
export function onceWithin(
  scenario: string,
  name: string,
  samples: readonly number[],
  limit: number,
  unit: string,
  ok = true,
): Gate {
  const p95 = percentile(samples, 0.95);

  return {
    ...once(
      scenario,
      name,
      `p95 ≤ ${limit} ms`,
      `${ms(p95)} (${samples.length} ${unit})`,
      p95,
      ok && atMost(p95, limit),
    ),
    ...(ok && { limit }),
  };
}

export function rssGate(scenario: string, name: string, rssKib: number): Gate {
  const rssMib = rssKib / KIB;

  return {
    scenario,
    name,
    target: `≤ ${RSS_LIMIT_MIB} MiB`,
    measured: `${rssMib.toFixed(1)} MiB`,
    value: rssMib,
    kind: "server",
    pass: atMost(rssMib, RSS_LIMIT_MIB),
    limit: RSS_LIMIT_MIB,
  };
}
