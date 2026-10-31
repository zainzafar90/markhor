import { useSyncExternalStore } from "react";

import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { useSyncSnapshot } from "../app/app-context.tsx";
import { pickerFor, sessionHarnessChoice, type HarnessPicker } from "./harness-choice.ts";

const browserStorage = (): Storage => window.localStorage;

const listeners = new Set<() => void>();

/* every user of the hook sees one choice */
function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  window.addEventListener("storage", listener);

  return () => {
    listeners.delete(listener);
    window.removeEventListener("storage", listener);
  };
}

const session = sessionHarnessChoice(browserStorage);

export type HarnessChoice = {
  picker: HarnessPicker;
  acpAgents: readonly AcpAgent[];
  choose(key: string): void;
};

export function useHarnessPicker(): HarnessChoice {
  const { environment } = useSyncSnapshot();
  const choice = useSyncExternalStore(subscribe, session.read);
  const acpAgents = environment?.acp_agents ?? [];

  return {
    picker: pickerFor(environment?.harnesses ?? null, choice, acpAgents),
    acpAgents,
    choose(key) {
      if (!session.choose(key)) {
        console.warn("markhor: default agent not saved");
      }

      listeners.forEach((listener) => listener());
    },
  };
}
