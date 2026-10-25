import { describeFailure, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";

export type SendAgainResult =
  | { kind: "sent"; commandId: string }
  | { kind: "failed"; message: string };

/* a new command; the old one stays failed */
export function sendRecoveredAgain(
  session: Pick<AppSession, "outbox" | "sync">,
  conversationId: string,
  text: string,
): SendAgainResult {
  const environment = session.sync.snapshot().environment;

  if (!environment) {
    return { kind: "failed", message: "Not connected yet. Try again in a moment." };
  }

  const sent = session.outbox.send(conversationId, text, environment.environment_id);

  return { kind: "sent", commandId: sent.command.command_id };
}

export type ResolveOutcome = { kind: "done" } | { kind: "failed"; message: string };

/* the resend starts only after the server accepted the resolve */
export async function resolveThenSend(steps: {
  resolve(): Promise<ApiResult<unknown>>;
  sendAgain: (() => SendAgainResult) | null;
}): Promise<ResolveOutcome> {
  const resolved = await steps.resolve();

  if (resolved.kind !== "ok") {
    return { kind: "failed", message: describeFailure(resolved) };
  }

  const sent = steps.sendAgain?.();

  return sent?.kind === "failed" ? sent : { kind: "done" };
}
