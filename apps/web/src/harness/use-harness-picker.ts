import { useState } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { useSyncSnapshot } from "../app/app-context.tsx";
import {
  pickerFor,
  readRememberedHarness,
  rememberHarness,
  type HarnessPicker,
} from "./harness-choice.ts";

const browserStorage = (): Storage => window.localStorage;

export type HarnessChoice = { picker: HarnessPicker; choose(harness: Harness): void };

export function useHarnessPicker(): HarnessChoice {
  const { environment } = useSyncSnapshot();
  const [remembered, setRemembered] = useState(() => readRememberedHarness(browserStorage));

  return {
    picker: pickerFor(environment?.harnesses ?? null, remembered),
    choose(harness) {
      rememberHarness(browserStorage, harness);
      setRemembered(harness);
    },
  };
}
