import { createHttpApi } from "../api/http-api.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { EnvironmentRef } from "../app/app-session.ts";
import { readStoredToken } from "../auth/auth-token.ts";
import type { StorageLike } from "../send/send-record.ts";
import { createSnapshotCache, snapshotScope, type SnapshotCache } from "../sync/snapshot-cache.ts";
import { openSnapshotPort } from "../sync/snapshot-idb.ts";
import { hostLabel, type Pairing } from "./environment-pairing.ts";
import { pairingName } from "./pairing-edit.ts";
import { namespacedStorage } from "./namespaced-storage.ts";
import { routesOf } from "./routes/pairing-routes.ts";
import { routedFetch, type RouteBook } from "./routes/routed-fetch.ts";

/* everything needed to open one environment's session */
export type EnvironmentSpec = {
  ref: EnvironmentRef;
  api: MarkhorApi;
  storage: StorageLike;
  snapshots: SnapshotCache | undefined;
};

function browserSnapshots(origin: string, token: () => string | null): SnapshotCache {
  return createSnapshotCache({
    port: openSnapshotPort(),
    origin,
    now: Date.now,
    scope: () => {
      const value = token();

      return value === null ? null : snapshotScope(origin, value);
    },
  });
}

export function currentOriginSpec(): EnvironmentSpec {
  const origin = window.location.origin;

  return {
    ref: { key: origin, label: hostLabel(origin), current: true, machine: { kind: "local" } },
    api: createHttpApi({ baseUrl: "", token: readStoredToken }),
    storage: window.localStorage,
    snapshots: browserSnapshots(origin, readStoredToken),
  };
}

/* a hub peer: same origin, the hub's token */
export function hubPeerSpec(peerId: string): EnvironmentSpec {
  const baseUrl = `/v1/peers/${encodeURIComponent(peerId)}`;
  const key = `${window.location.origin}${baseUrl}`;

  return {
    ref: { key, label: peerId, current: false, machine: { kind: "peer", peer_id: peerId } },
    api: createHttpApi({ baseUrl, token: readStoredToken }),
    storage: namespacedStorage(window.localStorage, key),
    snapshots: browserSnapshots(key, readStoredToken),
  };
}

/* same connection, new label: sessions follow the connection */
export function relabeled(spec: EnvironmentSpec, label: string): EnvironmentSpec {
  return { ...spec, ref: { ...spec.ref, label } };
}

/* reads newest saved copy; no new session */
export type LivePairing = {
  latest(url: string): Pairing | undefined;
  used(url: string, origin: string): void;
};

function routeBook(pairing: Pairing, live: LivePairing): RouteBook {
  const now = (): Pairing => live.latest(pairing.url) ?? pairing;

  return {
    primary: pairing.url,
    routes: () => routesOf(now()),
    last: () => now().last,
    used: (origin) => live.used(pairing.url, origin),
  };
}

export function pairedSpec(pairing: Pairing, live: LivePairing): EnvironmentSpec {
  const token = (): string => pairing.token;
  const fetcher = routedFetch(routeBook(pairing, live), globalThis.fetch.bind(globalThis));

  return {
    ref: { key: pairing.url, label: pairingName(pairing), current: false },
    api: createHttpApi({ baseUrl: pairing.url, token, fetch: fetcher }),
    storage: namespacedStorage(window.localStorage, pairing.url),
    snapshots: browserSnapshots(pairing.url, token),
  };
}
