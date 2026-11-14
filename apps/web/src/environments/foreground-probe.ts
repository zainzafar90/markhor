import type { AppSession } from "../app/app-session.ts";

/* the server heartbeats every 15 s */
const LIVE_IDLE_MS = 5_000;
const DEAD_IDLE_MS = 20_000;
const LONG_HIDDEN_MS = 30_000;
export const PROBE_WAIT_MS = 1_500;
const DEBOUNCE_MS = 1_000;

export type ForegroundAction = "none" | "probe" | "reconnect";

export type ForegroundFacts = {
  hiddenMs: number;
  /* null: nothing delivered on this stream yet */
  idleMs: number | null;
  online: boolean;
};

export function decideForeground(facts: ForegroundFacts): ForegroundAction {
  if (!facts.online) {
    return "none";
  }

  if (facts.hiddenMs >= LONG_HIDDEN_MS) {
    return "reconnect";
  }

  if (facts.idleMs === null) {
    return "probe";
  }

  if (facts.idleMs >= DEAD_IDLE_MS) {
    return "reconnect";
  }

  return facts.idleMs <= LIVE_IDLE_MS ? "none" : "probe";
}

type ProbeDeps = {
  session: Pick<AppSession, "reconnect"> & { sync: { idleMs(): number | null } };
  online(): boolean;
  now(): number;
  later(run: () => void, ms: number): void;
};

/* one per session; repeated wake events inside a second count once */
export function createForegroundProbe(deps: ProbeDeps): (hiddenMs: number) => void {
  let handledAt = Number.NEGATIVE_INFINITY;

  return (hiddenMs) => {
    if (deps.now() - handledAt < DEBOUNCE_MS) {
      return;
    }

    const facts = { hiddenMs, idleMs: deps.session.sync.idleMs(), online: deps.online() };
    const action = decideForeground(facts);

    if (action === "none") {
      return;
    }

    handledAt = deps.now();

    if (action === "reconnect") {
      deps.session.reconnect();
      return;
    }

    const before = deps.session.sync.idleMs();

    deps.later(() => {
      const after = deps.session.sync.idleMs();
      const silent = after === null || (before !== null && after > before);

      if (silent && deps.online()) {
        deps.session.reconnect();
      }
    }, PROBE_WAIT_MS);
  };
}
