import type { Pairing } from "../environment-pairing.ts";
import { change } from "../pairing-edit.ts";

const MAX_EXTRA = 4;

type RouteCheck = { kind: "ok"; origin: string } | { kind: "invalid"; reason: string };

export type RouteEdit = { kind: "ok"; pairing: Pairing } | { kind: "invalid"; reason: string };

/* origin only: no login, path, query or fragment */
export function parseRoute(text: string): RouteCheck {
  let url: URL;

  try {
    url = new URL(text.trim());
  } catch {
    return { kind: "invalid", reason: "Enter a full address, like http://host:7420." };
  }

  if (url.protocol !== "https:" && url.protocol !== "http:") {
    return { kind: "invalid", reason: "The address must start with https:// or http://." };
  }

  if (url.username !== "" || url.password !== "") {
    return { kind: "invalid", reason: "Leave the username and password out of the address." };
  }

  if (url.pathname !== "/" || url.search !== "" || url.hash !== "") {
    return { kind: "invalid", reason: "Use just the address, with no path or extras." };
  }

  return { kind: "ok", origin: url.origin };
}

/* stored extras are rechecked before use */
export function extraRoutes(pairing: Pairing): string[] {
  const seen = new Set([pairing.url]);
  const extras: string[] = [];

  for (const route of pairing.routes ?? []) {
    const checked = parseRoute(route);

    if (checked.kind === "ok" && !seen.has(checked.origin)) {
      seen.add(checked.origin);
      extras.push(checked.origin);
    }
  }

  return extras;
}

/* the saved address first, then extras in order */
export function routesOf(pairing: Pairing): string[] {
  return [pairing.url, ...extraRoutes(pairing)];
}

export function activeRoute(pairing: Pairing): string {
  const routes = routesOf(pairing);

  return pairing.last !== undefined && routes.includes(pairing.last) ? pairing.last : pairing.url;
}

/* timed-out address goes last */
export function attemptOrder(
  routes: readonly string[],
  last: string | undefined,
  timedOut: string | null,
): string[] {
  const start =
    last !== undefined && routes.includes(last)
      ? [last, ...routes.filter((route) => route !== last)]
      : [...routes];
  const [first, ...rest] = start;

  return first !== undefined && first === timedOut && rest.length > 0 ? [...rest, first] : start;
}

function withExtras(pairing: Pairing, extras: readonly string[]): Pairing {
  const { routes: _dropped, ...rest } = pairing;

  return extras.length === 0 ? rest : { ...rest, routes: [...extras] };
}

export function addRoute(pairing: Pairing, text: string, currentOrigin: string): RouteEdit {
  const checked = parseRoute(text);

  if (checked.kind === "invalid") {
    return checked;
  }

  const extras = extraRoutes(pairing);

  if (checked.origin === currentOrigin || routesOf(pairing).includes(checked.origin)) {
    return { kind: "invalid", reason: "That address is already in use here." };
  }

  if (extras.length >= MAX_EXTRA) {
    return { kind: "invalid", reason: `Keep ${MAX_EXTRA} extra addresses or fewer.` };
  }

  return { kind: "ok", pairing: withExtras(pairing, [...extras, checked.origin]) };
}

export type ListEdit = { kind: "ok"; pairings: Pairing[] } | { kind: "invalid"; reason: string };

/* checks against the list as it is now */
export function addRouteTo(
  pairings: readonly Pairing[],
  url: string,
  text: string,
  currentOrigin: string,
): ListEdit {
  const pairing = pairings.find((each) => each.url === url);

  if (pairing === undefined) {
    return { kind: "invalid", reason: "That server is no longer saved." };
  }

  const checked = addRoute(pairing, text, currentOrigin);

  return checked.kind === "invalid"
    ? checked
    : { kind: "ok", pairings: change(pairings, url, () => checked.pairing) };
}

export function removeRoute(pairing: Pairing, route: string): Pairing {
  const next = withExtras(
    pairing,
    extraRoutes(pairing).filter((each) => each !== route),
  );

  return next.last === route ? withLast(next, pairing.url) : next;
}

export function moveRoute(pairing: Pairing, route: string, delta: -1 | 1): Pairing {
  const extras = extraRoutes(pairing);
  const from = extras.indexOf(route);
  const to = from + delta;

  if (from < 0 || to < 0 || to >= extras.length) {
    return pairing;
  }

  const moved = [...extras];

  moved.splice(from, 1);
  moved.splice(to, 0, route);
  return withExtras(pairing, moved);
}

/* the saved address needs no memory */
export function withLast(pairing: Pairing, origin: string): Pairing {
  const { last: _dropped, ...rest } = pairing;

  return origin === pairing.url ? rest : { ...rest, last: origin };
}
