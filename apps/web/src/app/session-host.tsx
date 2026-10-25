import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useMemo, useState, type ReactElement } from "react";

import { adoptFragmentToken, clearToken, storeToken } from "../auth/auth-token.ts";
import { TokenScreen } from "../auth/token-screen.tsx";
import { staleKeys } from "../environments/env-invalidation.ts";
import type { EnvironmentSpec } from "../environments/environment-spec.ts";
import { EnvironmentsContext } from "../environments/environments-context.tsx";
import { useEnvironmentSessions } from "../environments/use-environment-sessions.ts";
import { usePairings } from "../environments/use-pairings.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { chatTitle } from "../conversations/use-conversations.ts";
import { notifyRun } from "../notifications/run-notifier.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import { forgetPushDevice } from "../push/push-device.ts";
import { readPushRecord } from "../push/push-record.ts";
import { usePushDevice } from "../push/use-push-device.ts";
import { AppShell } from "../shell/app-shell.tsx";
import { AppSessionContext } from "./app-context.tsx";
import { createAppSession, type AppSession } from "./app-session.ts";

type TokenState = { kind: "present" } | { kind: "missing"; reason: string | null };

const browserClock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => window.setTimeout(run, ms),
  clearTimeout: (handle: unknown) => window.clearTimeout(Number(handle)),
};

/* current comes first; mock extras stand in for paired servers */
export function SessionHost(props: {
  current: EnvironmentSpec;
  extras: readonly EnvironmentSpec[];
  mock: MockApi | null;
  mockExtras: readonly MockApi[];
  perf: boolean;
}): ReactElement {
  const queryClient = useQueryClient();
  const [token, setToken] = useState<TokenState>(() =>
    props.mock || adoptFragmentToken(window.location, window.history)
      ? { kind: "present" }
      : { kind: "missing", reason: null },
  );
  const [refused, setRefused] = useState<ReadonlySet<EnvironmentSpec>>(new Set());
  const pairing = usePairings(props.mock === null);
  const { current, extras } = props;
  const specs = useMemo(
    () => [current, ...extras, ...pairing.specs],
    [current, extras, pairing.specs],
  );

  const make = useCallback(
    (spec: EnvironmentSpec): AppSession => {
      const key = spec.ref.key;

      return createAppSession({
        environment: spec.ref,
        api: spec.api,
        snapshots: spec.snapshots,
        storage: spec.storage,
        clock: browserClock,
        onConversationsChanged: (event) => {
          /* phone push already covers this server */
          const pushed = spec.ref.current && readPushRecord(deviceStorage()) !== null;

          if (event !== null && !pushed) {
            notifyRun(event, (id) => chatTitle(queryClient, key, id));
          }

          staleKeys(key, event).forEach(
            (queryKey) => void queryClient.invalidateQueries({ queryKey }),
          );
        },
        onUnauthorized: () => {
          void spec.snapshots?.clear();

          if (!spec.ref.current) {
            setRefused((refusedNow) => new Set(refusedNow).add(spec));
            return;
          }

          clearToken();
          void forgetPushDevice();
          setToken({
            kind: "missing",
            reason: "The server did not accept the token. Paste a new one.",
          });
        },
      });
    },
    [queryClient],
  );

  const sessions = useEnvironmentSessions(specs, make, token.kind === "present");

  usePushDevice(props.mock === null && token.kind === "present");
  const environments = useMemo(() => {
    const unauthorized = new Set(
      specs.filter((spec) => refused.has(spec)).map((spec) => spec.ref.key),
    );

    return { sessions, unauthorized, pairing: pairing.controls };
  }, [sessions, specs, refused, pairing.controls]);
  const [currentSession] = sessions;

  if (token.kind === "missing" || !currentSession) {
    return (
      <TokenScreen
        reason={token.kind === "missing" ? token.reason : null}
        onToken={(value) => {
          storeToken(value);
          setToken({ kind: "present" });
        }}
      />
    );
  }

  return (
    <EnvironmentsContext.Provider value={environments}>
      <AppSessionContext.Provider value={currentSession}>
        <AppShell mock={props.mock} mockExtras={props.mockExtras} perf={props.perf} />
      </AppSessionContext.Provider>
    </EnvironmentsContext.Provider>
  );
}
