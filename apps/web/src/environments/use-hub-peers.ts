import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";

import { createHttpCall, json } from "../api/http-call.ts";
import { readStoredToken } from "../auth/auth-token.ts";
import { withDeviceProof } from "../auth/proof/proof-fetch.ts";
import { readPeerList } from "../contract/conversation/hub-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { hubPeerSpec, type EnvironmentSpec } from "./environment-spec.ts";
import { HUB_PEERS_KEY } from "./hub-peers-key.ts";

const REFRESH_MS = 60_000;

const THIS_SERVER = { envLabel: "this server" };

/* not_found: a server without the hub routes */
async function fetchPeerIds(): Promise<string[]> {
  const call = createHttpCall({ baseUrl: "", token: readStoredToken }, withDeviceProof(fetch));
  const result = await call("GET", "/v1/peers", json(readPeerList));

  if (result.kind === "ok") {
    return result.value.peers.map((peer) => peer.peer_id);
  }

  if (result.kind === "rejected" && result.error.error === "not_found") {
    return [];
  }

  throw new Error(workspaceErrorCopy(result, THIS_SERVER));
}

export function useHubPeers(enabled: boolean): EnvironmentSpec[] {
  const query = useQuery({
    queryKey: HUB_PEERS_KEY,
    queryFn: fetchPeerIds,
    enabled,
    refetchInterval: REFRESH_MS,
  });
  const [cache] = useState(() => new Map<string, EnvironmentSpec>());
  const ids = query.data;

  return useMemo(
    () =>
      (ids ?? []).map((id) => {
        const spec = cache.get(id) ?? hubPeerSpec(id);

        cache.set(id, spec);
        return spec;
      }),
    [cache, ids],
  );
}
