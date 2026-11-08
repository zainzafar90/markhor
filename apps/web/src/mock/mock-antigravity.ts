import type { AntigravityApi } from "../antigravity/antigravity-api.ts";
import type { AntigravityStatus, AntigravityView } from "../contract/agent/antigravity-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const STEP_MS = 700;
const STATES = new WeakMap<MockJournal, AntigravityView>();

function current(journal: MockJournal): AntigravityView {
  return (
    STATES.get(journal) ?? {
      status: "not_installed",
      version: null,
      loaded: false,
      problem: null,
      authorization_url: null,
    }
  );
}

function put(journal: MockJournal, view: AntigravityView): AntigravityView {
  STATES.set(journal, view);

  return view;
}

/* job ends on its own, like the server's */
function settle(journal: MockJournal, from: AntigravityStatus, to: AntigravityView): void {
  setTimeout(() => {
    if (current(journal).status === from) {
      put(journal, to);
    }
  }, STEP_MS);
}

export function mockAntigravityApi(journal: MockJournal, read: Run, write: Run): AntigravityApi {
  return {
    getAntigravity: () => read(() => ok(200, current(journal))),
    installAntigravity: () =>
      write(() => {
        const next = put(journal, { ...current(journal), status: "installing", problem: null });

        settle(journal, "installing", {
          status: "signed_out",
          version: "1.4.5",
          loaded: false,
          problem: null,
          authorization_url: null,
        });

        return ok(202, next);
      }),
    signInAntigravity: () =>
      write(() => {
        const view = current(journal);

        if (view.version === null) {
          return rejection(journal, "invalid", "Antigravity is not installed");
        }

        settle(journal, "signing_in", { ...view, status: "ready", problem: null });

        return ok(202, put(journal, { ...view, status: "signing_in", problem: null }));
      }),
    completeAntigravity: () =>
      write(() => {
        const view = current(journal);

        return ok(200, put(journal, { ...view, status: "ready", authorization_url: null }));
      }),
    cancelAntigravity: () =>
      write(() => {
        const view = current(journal);
        const back = view.version === null ? "not_installed" : "signed_out";
        const running = view.status === "installing" || view.status === "signing_in";

        return ok(
          200,
          running ? put(journal, { ...view, status: back, authorization_url: null }) : view,
        );
      }),
  };
}
