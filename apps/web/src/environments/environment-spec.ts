import { createHttpApi } from "../api/http-api.ts";
import type { ZenroApi } from "../api/zenro-api.ts";
import type { EnvironmentRef } from "../app/app-session.ts";
import { readStoredToken } from "../auth/auth-token.ts";
import type { StorageLike } from "../send/send-record.ts";
import { createSnapshotCache, snapshotScope, type SnapshotCache } from "../sync/snapshot-cache.ts";
import { openSnapshotPort } from "../sync/snapshot-idb.ts";
import { hostLabel, type Pairing } from "./environment-pairing.ts";
import { namespacedStorage } from "./namespaced-storage.ts";

/* everything needed to open one environment's session */
export type EnvironmentSpec = {
  ref: EnvironmentRef;
  api: ZenroApi;
  storage: StorageLike;
  snapshots: SnapshotCache | undefined;
};

function browserSnapshots(origin: string, token: () => string | null): SnapshotCache {
  return createSnapshotCache({
    port: openSnapshotPort(),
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
    ref: { key: origin, label: hostLabel(origin), current: true },
    api: createHttpApi({ baseUrl: "", token: readStoredToken }),
    storage: window.localStorage,
    snapshots: browserSnapshots(origin, readStoredToken),
  };
}

export function pairedSpec(pairing: Pairing): EnvironmentSpec {
  const token = (): string => pairing.token;

  return {
    ref: { key: pairing.url, label: hostLabel(pairing.url), current: false },
    api: createHttpApi({ baseUrl: pairing.url, token }),
    storage: namespacedStorage(window.localStorage, pairing.url),
    snapshots: browserSnapshots(pairing.url, token),
  };
}
