import type { Gate, GateKind } from "./bench-gate-builders.ts";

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

function shared(check: WebkitCheck, method: string): Classification {
  return { class: "shared", check, method, allowlisted: null };
}

function engineSpecific(method: string): Classification {
  return { class: "engine-specific", check: "absolute", method, allowlisted: null };
}

const CLASSES: Record<GateKind, Classification> = {
  plain: shared("absolute", "same code, same target"),
  timing: shared("ratio", "same in-page code; ratio to Chrome"),
  heap: {
    class: "chrome-only",
    check: "absolute",
    method: "CDP JS heap; WebKit has WebContent footprint rows",
    allowlisted: "JS heap",
  },
  "long-tasks": engineSpecific("Chrome: longtask observer; WebKit: rAF gap > 50 ms"),
  trace: engineSpecific("Chrome: trace tasks; WebKit: worst rAF gap − 1 frame"),
  "trace-gaps": engineSpecific("Chrome: trace tasks; WebKit: rAF gaps − 1 frame"),
  server: shared("absolute", "server process, engine-free"),
  "server-once": shared("absolute", "server only, measured once for both"),
  "server-equal": shared("equal", "server reply, must match Chrome"),
  footprint: engineSpecific("WebContent process footprint, stands in for JS heap"),
  check: engineSpecific("one-time WebKit check"),
};

export function classifyGate(gate: Gate): Classification {
  return CLASSES[gate.kind];
}
