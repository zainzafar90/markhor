import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  loadPairings,
  PAIRINGS_KEY,
  parsePairingLink,
  withoutPairing,
  withPairing,
  type Pairing,
} from "./environment-pairing.ts";
import { claimPairing } from "../auth/pair-claim.ts";
import { pairedSpec, type EnvironmentSpec } from "./environment-spec.ts";
import { withName, withSwitchedOff } from "./pairing-edit.ts";
import { hydratePairedTokens } from "./paired-token/paired-token-vault.ts";
import { pairingSpecs, type SpecCache } from "./pairing-specs.ts";
import { editPairings } from "./pairing-store.ts";
import { usePairingRoutes } from "./routes/use-pairing-routes.ts";
import type { PairingControls, PairingResult } from "./environments-context.tsx";

const browserStorage = (): Storage => window.localStorage;

const NOT_KEPT = "This browser didn't save the pairing; it lasts until reload.";

type PairingState = { pairings: readonly Pairing[]; problem: string | null };

function unreadable(reason: string): string {
  return `Saved servers couldn't be read (${reason}).`;
}

function initialState(enabled: boolean): PairingState {
  if (!enabled) {
    return { pairings: [], problem: null };
  }

  const stored = loadPairings(browserStorage);

  return stored.kind === "ok"
    ? { pairings: stored.pairings, problem: null }
    : { pairings: [], problem: unreadable(stored.reason) };
}

/* enabled is false in mock mode */
export function usePairings(enabled: boolean): {
  specs: EnvironmentSpec[];
  controls: PairingControls;
} {
  const [state, setState] = useState(() => initialState(enabled));
  const [specCache] = useState((): SpecCache => new Map());
  const held = useRef(state.pairings);

  const commit = useCallback((pairings: readonly Pairing[], problem: string | null): void => {
    held.current = pairings;
    setState({ pairings, problem });
  }, []);

  /* reads storage now, so stale edits cannot undo */
  const edit = useCallback(
    (change: (current: readonly Pairing[]) => Pairing[]): PairingResult => {
      const result = editPairings(browserStorage, held.current, change);

      if (result.kind === "failed") {
        setState((now) => ({ ...now, problem: result.reason }));
        return result;
      }

      commit(result.pairings, null);
      return { kind: "saved" };
    },
    [commit],
  );

  const { routes, live } = usePairingRoutes(edit, held);

  const specs = useMemo(
    () => pairingSpecs(specCache, state.pairings, (pairing) => pairedSpec(pairing, live)),
    [specCache, state.pairings, live],
  );

  const add = useCallback(
    (pairing: Pairing): string | null => {
      const result = edit((current) => withPairing(current, pairing));

      if (result.kind === "saved") {
        return null;
      }

      commit(withPairing(held.current, pairing), NOT_KEPT);
      return NOT_KEPT;
    },
    [commit, edit],
  );

  const pair = useCallback(
    async (link: string): Promise<string | null> => {
      const parsed = parsePairingLink(link, window.location.origin);

      if (parsed.kind === "invalid") {
        return parsed.reason;
      }

      if (parsed.kind === "ok") {
        return add(parsed.pairing);
      }

      const claimed = await claimPairing(parsed.url, parsed.code);

      return claimed.kind === "paired"
        ? add({ url: parsed.url, token: claimed.token })
        : claimed.reason;
    },
    [add],
  );

  const unpair = useCallback(
    (url: string): PairingResult => edit((current) => withoutPairing(current, url)),
    [edit],
  );

  const rename = useCallback(
    (url: string, name: string | null): PairingResult =>
      edit((current) => withName(current, url, name)),
    [edit],
  );

  const setOff = useCallback(
    (url: string, off: boolean): PairingResult =>
      edit((current) => withSwitchedOff(current, url, off)),
    [edit],
  );

  useEffect(() => {
    if (!enabled) {
      return;
    }

    function onStorage(event: StorageEvent): void {
      if (event.key !== null && event.key !== PAIRINGS_KEY) {
        return;
      }

      const stored = loadPairings(browserStorage);

      if (stored.kind !== "ok") {
        setState((now) => ({ ...now, problem: unreadable(stored.reason) }));
        return;
      }

      /* other window moved tokens */
      void hydratePairedTokens(stored.pairings).then(() => {
        const fresh = loadPairings(browserStorage);

        commit(fresh.kind === "ok" ? fresh.pairings : stored.pairings, null);
      });
    }

    window.addEventListener("storage", onStorage);
    return () => window.removeEventListener("storage", onStorage);
  }, [commit, enabled]);

  const controls = useMemo(
    () => ({
      pairings: state.pairings,
      problem: state.problem,
      pair,
      unpair,
      rename,
      setOff,
      routes,
    }),
    [pair, unpair, rename, setOff, routes, state],
  );

  return { specs, controls };
}
