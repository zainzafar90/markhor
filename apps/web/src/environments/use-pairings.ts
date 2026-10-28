import { useCallback, useMemo, useState } from "react";

import {
  loadPairings,
  parsePairingLink,
  savePairings,
  withoutPairing,
  withPairing,
  type Pairing,
} from "./environment-pairing.ts";
import { claimPairing } from "../auth/pair-claim.ts";
import { pairedSpec, type EnvironmentSpec } from "./environment-spec.ts";
import { activePairings, withName, withSwitchedOff } from "./pairing-edit.ts";
import type { PairingControls } from "./environments-context.tsx";

const browserStorage = (): Storage => window.localStorage;

type PairingState = { pairings: readonly Pairing[]; problem: string | null };

function initialState(enabled: boolean): PairingState {
  if (!enabled) {
    return { pairings: [], problem: null };
  }

  const stored = loadPairings(browserStorage);

  return stored.kind === "ok"
    ? { pairings: stored.pairings, problem: null }
    : { pairings: [], problem: `Saved servers couldn't be read (${stored.reason}).` };
}

/* enabled is false in mock mode */
export function usePairings(enabled: boolean): {
  specs: EnvironmentSpec[];
  controls: PairingControls;
} {
  const [state, setState] = useState(() => initialState(enabled));
  const [specCache] = useState(() => new Map<string, EnvironmentSpec>());

  const specs = useMemo(
    () =>
      activePairings(state.pairings).map((pairing) => {
        const key = `${pairing.url}|${pairing.token}|${pairing.name ?? ""}`;
        const spec = specCache.get(key) ?? pairedSpec(pairing);

        specCache.set(key, spec);
        return spec;
      }),
    [specCache, state.pairings],
  );

  const change = useCallback((pairings: Pairing[]): string | null => {
    const saved = savePairings(browserStorage, pairings);
    const problem = saved ? null : "This browser didn't save the pairing; it lasts until reload.";

    setState({ pairings, problem });
    return problem;
  }, []);

  const pair = useCallback(
    async (link: string): Promise<string | null> => {
      const parsed = parsePairingLink(link, window.location.origin);

      if (parsed.kind === "invalid") {
        return parsed.reason;
      }

      if (parsed.kind === "ok") {
        return change(withPairing(state.pairings, parsed.pairing));
      }

      const claimed = await claimPairing(parsed.url, parsed.code);

      return claimed.kind === "paired"
        ? change(withPairing(state.pairings, { url: parsed.url, token: claimed.token }))
        : claimed.reason;
    },
    [change, state.pairings],
  );

  const unpair = useCallback(
    (url: string): void => void change(withoutPairing(state.pairings, url)),
    [change, state.pairings],
  );

  const rename = useCallback(
    (url: string, name: string | null): void => void change(withName(state.pairings, url, name)),
    [change, state.pairings],
  );

  const setOff = useCallback(
    (url: string, off: boolean): void => void change(withSwitchedOff(state.pairings, url, off)),
    [change, state.pairings],
  );

  const controls = useMemo(
    () => ({ pairings: state.pairings, problem: state.problem, pair, unpair, rename, setOff }),
    [pair, unpair, rename, setOff, state],
  );

  return { specs, controls };
}
