import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useMemo, useState, type ReactElement } from "react";

import type { MarkhorApi } from "../api/markhor-api.ts";
import { clearToken, readStoredToken, storeToken } from "../auth/auth-token.ts";
import { TokenScreen } from "../auth/token-screen.tsx";
import { useTokenState } from "../auth/use-token-state.ts";
import { resetKeys, staleKeys } from "../environments/env-invalidation.ts";
import { invalidatePrUpdate } from "../pull-requests/pane/pr-update-invalidate.ts";
import type { EnvironmentSpec } from "../environments/environment-spec.ts";
import { EnvironmentsContext } from "../environments/environments-context.tsx";
import { useEnvironmentSessions } from "../environments/use-environment-sessions.ts";
import { useHubPeers } from "../environments/use-hub-peers.ts";
import { useMachineLabels } from "../environments/use-machine-labels.ts";
import { usePairings } from "../environments/use-pairings.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { chatTitle } from "../conversations/use-conversations.ts";
import { notifyRun } from "../notifications/run-notifier.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { forgetPushDevice } from "../push/push-device.ts";
import { readPushRecord } from "../push/push-record.ts";
import { usePushDevice } from "../push/use-push-device.ts";
import { AppShell } from "../shell/app-shell.tsx";
import { applyGitProgress } from "../git/git-progress.ts";
import { soFarRefresher } from "../git/so-far-refresh.ts";
import { seedChatOpen } from "./chat-open-seed.ts";
import { applyTodoEvent } from "../todo/use-todo-list.ts";
import { AppSessionContext } from "./app-context.tsx";
import { createAppSession, type AppSession } from "./app-session.ts";

const browserClock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => window.setTimeout(run, ms),
  clearTimeout: (handle: unknown) => window.clearTimeout(Number(handle)),
};

/* current first; mock extras stand in for paired */
type TokenSetter = ReturnType<typeof useTokenState>[1];

/* a newer token saved by another window stays */
async function dropRefusedToken(setToken: TokenSetter): Promise<void> {
  try {
    if (!(await clearToken(readStoredToken()))) {
      return;
    }
  } catch (error) {
    setToken({ kind: "missing", reason: String(error) });
    return;
  }

  void forgetPushDevice();
  setToken({
    kind: "missing",
    reason: "The server did not accept the token. Paste a new one.",
  });
}

export function SessionHost(props: {
  current: EnvironmentSpec;
  extras: readonly EnvironmentSpec[];
  mock: MockApi | null;
  mockExtras: readonly MockApi[];
  perf: boolean;
  forceOnboarding: boolean;
}): ReactElement {
  const queryClient = useQueryClient();
  const [token, setToken] = useTokenState(props.mock !== null);
  const [refused, setRefused] = useState<ReadonlySet<MarkhorApi>>(new Set());
  const pairing = usePairings(props.mock === null);
  const peers = useHubPeers(props.mock === null && token.kind === "present");
  const { current, extras } = props;
  const specs = useMemo(
    () => [current, ...extras, ...peers, ...pairing.specs],
    [current, extras, peers, pairing.specs],
  );

  const make = useCallback(
    (spec: EnvironmentSpec): AppSession => {
      const key = spec.ref.key;
      const refreshSoFar = soFarRefresher(queryClient, key);

      return createAppSession({
        environment: spec.ref,
        api: spec.api,
        snapshots: spec.snapshots,
        storage: spec.storage,
        clock: browserClock,
        onNewestPage: (conversationId, page) =>
          seedChatOpen(queryClient, key, conversationId, page),
        onConversationsChanged: (event) => {
          if (event?.type === "run.todos") {
            applyTodoEvent(queryClient, key, event);
            return;
          }

          if (event?.type === "git.progress") {
            applyGitProgress(queryClient, key, event);
          }

          refreshSoFar(event);

          /* phone push already covers this server */
          const pushed = spec.ref.current && readPushRecord(deviceStorage()) !== null;

          if (event !== null && !pushed) {
            notifyRun(event, (id) => chatTitle(queryClient, key, id));
          }

          if (event?.type === "pr.updated") {
            void invalidatePrUpdate(
              queryClient,
              key,
              event.data,
              document.visibilityState === "visible",
            );
          }

          resetKeys(key, event).forEach((queryKey) => void queryClient.resetQueries({ queryKey }));
          staleKeys(key, event).forEach(
            (queryKey) => void queryClient.invalidateQueries({ queryKey }),
          );
        },
        onUnauthorized: () => {
          void spec.snapshots?.clear();

          if (!spec.ref.current) {
            setRefused((refusedNow) => new Set(refusedNow).add(spec.api));
            return;
          }

          void dropRefusedToken(setToken);
        },
      });
    },
    [queryClient, setToken],
  );

  const connected = useEnvironmentSessions(specs, make, token.kind === "present");
  const sessions = useMachineLabels(connected, pairing.controls.pairings);

  usePushDevice(props.mock === null && token.kind === "present");
  const environments = useMemo(() => {
    const unauthorized = new Set(
      specs.filter((spec) => refused.has(spec.api)).map((spec) => spec.ref.key),
    );

    return { sessions, unauthorized, pairing: pairing.controls };
  }, [sessions, specs, refused, pairing.controls]);
  const [currentSession] = sessions;

  if (token.kind === "claiming") {
    return (
      <main className="token-screen">
        <p role="status">Pairing this browser…</p>
      </main>
    );
  }

  if (token.kind === "missing" || !currentSession) {
    return (
      <TokenScreen
        reason={token.kind === "missing" ? token.reason : null}
        onToken={(value) => {
          void storeToken(value).then(
            () => setToken({ kind: "present" }),
            (error) => setToken({ kind: "missing", reason: String(error) }),
          );
        }}
        onCode={(code) => setToken({ kind: "claiming", code })}
      />
    );
  }

  return (
    <EnvironmentsContext.Provider value={environments}>
      <AppSessionContext.Provider value={currentSession}>
        <AppShell
          mock={props.mock}
          mockExtras={props.mockExtras}
          perf={props.perf}
          forceOnboarding={props.forceOnboarding}
        />
      </AppSessionContext.Provider>
    </EnvironmentsContext.Provider>
  );
}
