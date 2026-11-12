import { clearToken, readStoredToken } from "../auth/auth-token.ts";
import type { AppSession } from "./app-session.ts";

type MissingToken = (state: { kind: "missing"; reason: string }) => void;
type RefusedSession = {
  outbox: Pick<AppSession["outbox"], "resumeUnauthorized">;
  sync: Pick<AppSession["sync"], "connect">;
};

/* a newer token saved by another window stays */
export async function dropRefusedToken(
  setToken: MissingToken,
  session: RefusedSession,
): Promise<void> {
  try {
    if (!(await clearToken(readStoredToken()))) {
      session.outbox.resumeUnauthorized();
      void session.sync.connect();
      return;
    }
  } catch (error) {
    setToken({ kind: "missing", reason: String(error) });
    return;
  }

  import("../push/push-device.ts")
    .then((push) => push.forgetPushDevice())
    .catch((error: unknown) => console.warn("markhor: push device not forgotten", error));
  setToken({
    kind: "missing",
    reason: "The server did not accept the token. Paste a new one.",
  });
}
