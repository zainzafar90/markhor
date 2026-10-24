import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useState, type ReactElement } from "react";

import type { ZenroApi } from "../api/zenro-api.ts";
import { adoptFragmentToken, clearToken, readStoredToken, storeToken } from "../auth/auth-token.ts";
import { TokenScreen } from "../auth/token-screen.tsx";
import type { MockApi } from "../mock/mock-api.ts";
import { memoryStorage } from "../send/send-record.ts";
import { createSnapshotCache, snapshotScope, type SnapshotCache } from "../sync/snapshot-cache.ts";
import { openSnapshotPort } from "../sync/snapshot-idb.ts";
import { AppShell } from "../shell/app-shell.tsx";
import { AppSessionContext } from "./app-context.tsx";
import { createAppSession, type AppSession } from "./app-session.ts";
import { CONVERSATIONS_KEY } from "../conversations/use-conversations.ts";

function browserSnapshots(): SnapshotCache {
  return createSnapshotCache({
    port: openSnapshotPort(),
    now: Date.now,
    scope: () => {
      const token = readStoredToken();

      return token === null ? null : snapshotScope(window.location.origin, token);
    },
  });
}

type TokenState = { kind: "present" } | { kind: "missing"; reason: string | null };

const browserClock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => window.setTimeout(run, ms),
  clearTimeout: (handle: unknown) => window.clearTimeout(Number(handle)),
};

export function SessionHost(props: {
  api: ZenroApi;
  mock: MockApi | null;
  perf: boolean;
}): ReactElement {
  const queryClient = useQueryClient();
  const [token, setToken] = useState<TokenState>(() =>
    props.mock || adoptFragmentToken(window.location, window.history)
      ? { kind: "present" }
      : { kind: "missing", reason: null },
  );
  const [session] = useState<AppSession>(() => {
    const snapshots = props.mock ? undefined : browserSnapshots();

    return createAppSession({
      api: props.api,
      snapshots,
      storage: props.mock ? memoryStorage() : window.localStorage,
      clock: browserClock,
      onConversationsChanged: () =>
        void queryClient.invalidateQueries({ queryKey: CONVERSATIONS_KEY }),
      onUnauthorized: () => {
        clearToken();
        void snapshots?.clear();
        setToken({
          kind: "missing",
          reason: "The server did not accept the token. Paste a new one.",
        });
      },
    });
  });

  useEffect(() => {
    if (token.kind !== "present") {
      return;
    }

    session.outbox.restore();
    session.outbox.resumeUnauthorized();
    void session.sync.connect();
  }, [session, token.kind]);

  useEffect(() => () => session.dispose(), [session]);

  if (token.kind === "missing") {
    return (
      <TokenScreen
        reason={token.reason}
        onToken={(value) => {
          storeToken(value);
          setToken({ kind: "present" });
        }}
      />
    );
  }

  return (
    <AppSessionContext.Provider value={session}>
      <AppShell mock={props.mock} perf={props.perf} />
    </AppSessionContext.Provider>
  );
}
