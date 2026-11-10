import { useCallback, useMemo, type MutableRefObject } from "react";

import type { Pairing } from "../environment-pairing.ts";
import type { LivePairing } from "../environment-spec.ts";
import { change } from "../pairing-edit.ts";
import { addRouteTo, moveRoute, removeRoute, activeRoute, withLast } from "./pairing-routes.ts";
import type { PairingResult, RouteControls } from "../environments-context.tsx";

type Edit = (change: (current: readonly Pairing[]) => Pairing[]) => PairingResult;

export function usePairingRoutes(
  edit: Edit,
  held: MutableRefObject<readonly Pairing[]>,
): { routes: RouteControls; live: LivePairing } {
  const latest = useCallback(
    (url: string) => held.current.find((pairing) => pairing.url === url),
    [held],
  );

  const used = useCallback(
    (url: string, origin: string): void => {
      const pairing = latest(url);

      if (pairing !== undefined && activeRoute(pairing) !== origin) {
        edit((current) => change(current, url, (each) => withLast(each, origin)));
      }
    },
    [edit, latest],
  );

  const add = useCallback(
    (url: string, text: string): string | null => {
      let problem: string | null = null;
      const result = edit((current) => {
        const checked = addRouteTo(current, url, text, window.location.origin);

        if (checked.kind === "invalid") {
          problem = checked.reason;
          return [...current];
        }

        return checked.pairings;
      });

      if (problem !== null) {
        return problem;
      }

      return result.kind === "saved" ? null : result.reason;
    },
    [edit],
  );

  const remove = useCallback(
    (url: string, route: string): PairingResult =>
      edit((current) => change(current, url, (each) => removeRoute(each, route))),
    [edit],
  );

  const move = useCallback(
    (url: string, route: string, delta: -1 | 1): PairingResult =>
      edit((current) => change(current, url, (each) => moveRoute(each, route, delta))),
    [edit],
  );

  const routes = useMemo(() => ({ add, remove, move }), [add, remove, move]);
  const live = useMemo(() => ({ latest, used }), [latest, used]);

  return { routes, live };
}
