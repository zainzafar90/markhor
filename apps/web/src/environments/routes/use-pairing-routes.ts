import { useCallback, useMemo, type MutableRefObject } from "react";

import type { Pairing } from "../environment-pairing.ts";
import type { LivePairing } from "../environment-spec.ts";
import { change } from "../pairing-edit.ts";
import { addRoute, moveRoute, removeRoute, activeRoute, withLast } from "./pairing-routes.ts";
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
      const pairing = latest(url);

      if (pairing === undefined) {
        return "That server is no longer saved.";
      }

      const checked = addRoute(pairing, text, window.location.origin);

      if (checked.kind === "invalid") {
        return checked.reason;
      }

      const result = edit((current) => change(current, url, () => checked.pairing));

      return result.kind === "saved" ? null : result.reason;
    },
    [edit, latest],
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
