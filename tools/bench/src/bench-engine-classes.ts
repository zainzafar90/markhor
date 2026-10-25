import type { Gate } from "./bench-gates.ts";

export type GateClass = "shared" | "engine-specific" | "chrome-only";

/* what the WebKit value must meet besides the gate */
export type WebkitCheck = "absolute" | "ratio" | "equal";

/* the spec's "n/a on WebKit" allowlist; nothing else */
export const NA_ON_WEBKIT = ["JS heap", "CDP bytes", "Long tasks"] as const;

export type Allowlisted = (typeof NA_ON_WEBKIT)[number];

export type Classification = {
  class: GateClass;
  check: WebkitCheck;
  method: string;
  /* set only for chrome-only rows */
  allowlisted: Allowlisted | null;
};

type Rule = { matches: (gate: Gate) => boolean; classification: Classification };

function shared(check: WebkitCheck, method: string): Classification {
  return { class: "shared", check, method, allowlisted: null };
}

const RULES: Rule[] = [
  {
    matches: (gate) => /\bheap\b/i.test(gate.name),
    classification: {
      class: "chrome-only",
      check: "absolute",
      method: "CDP JS heap; WebKit has WebContent footprint rows",
      allowlisted: "JS heap",
    },
  },
  {
    matches: (gate) => gate.name.startsWith("Long tasks"),
    classification: {
      class: "engine-specific",
      check: "absolute",
      method: "Chrome: longtask observer; WebKit: rAF gap > 50 ms",
      allowlisted: null,
    },
  },
  {
    matches: (gate) => gate.name.includes("Chromium trace"),
    classification: {
      class: "engine-specific",
      check: "absolute",
      method: "Chrome: trace tasks; WebKit: worst rAF gap − 1 frame",
      allowlisted: null,
    },
  },
  {
    matches: (gate) => gate.name.includes("heaviest tasks"),
    classification: {
      class: "engine-specific",
      check: "absolute",
      method: "Chrome: trace tasks; WebKit: rAF gaps − 1 frame",
      allowlisted: null,
    },
  },
  {
    matches: (gate) => gate.scenario === "S15",
    classification: shared("absolute", "server only, measured once for both"),
  },
  {
    matches: (gate) => gate.scenario === "S1" && gate.name.startsWith("First page"),
    classification: shared("equal", "server reply, must match Chrome"),
  },
  {
    matches: (gate) => gate.name.includes("Server RSS"),
    classification: shared("absolute", "server process, engine-free"),
  },
  {
    matches: (gate) => /\bms$/.test(gate.target),
    classification: shared("ratio", "same in-page code; ratio to Chrome"),
  },
];

export function classifyGate(gate: Gate): Classification {
  const rule = RULES.find((candidate) => candidate.matches(gate));

  return rule?.classification ?? shared("absolute", "same code, same target");
}

const FOOTPRINT_CLASS: Classification = {
  class: "engine-specific",
  check: "absolute",
  method: "WebContent process footprint, stands in for JS heap",
  allowlisted: null,
};

const CHECK_CLASS: Classification = {
  class: "engine-specific",
  check: "absolute",
  method: "one-time WebKit check",
  allowlisted: null,
};

/* rows only WebKit has */
export function classifyOwn(gate: Gate): Classification {
  return gate.name.includes("footprint") ? FOOTPRINT_CLASS : CHECK_CLASS;
}
