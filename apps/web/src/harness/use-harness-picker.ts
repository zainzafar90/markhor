import { useState } from "react";

import type { AcpAgent } from "../contract/acp-agent-contract.ts";
import { useSyncSnapshot } from "../app/app-context.tsx";
import {
  pickerFor,
  readRememberedHarness,
  rememberHarness,
  type HarnessPicker,
} from "./harness-choice.ts";

const browserStorage = (): Storage => window.localStorage;

export type HarnessChoice = {
  picker: HarnessPicker;
  acpAgents: readonly AcpAgent[];
  choose(key: string): void;
};

export function useHarnessPicker(): HarnessChoice {
  const { environment } = useSyncSnapshot();
  const [remembered, setRemembered] = useState(() => readRememberedHarness(browserStorage));
  const acpAgents = environment?.acp_agents ?? [];

  return {
    picker: pickerFor(environment?.harnesses ?? null, remembered, acpAgents),
    acpAgents,
    choose(key) {
      rememberHarness(browserStorage, key);
      setRemembered(key);
    },
  };
}
