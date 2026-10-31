import type { MarkhorApi } from "../api/markhor-api.ts";
import type { SubmitCommand } from "../contract/run/command-contract.ts";
import { decideSendReply, type SendDecision } from "../send/send-decision.ts";
import type { OutboxClock } from "../send/send-outbox.ts";

export type SteerOutcome =
  | { kind: "stored" }
  | { kind: "mismatch"; message: string }
  | { kind: "refused"; message: string }
  | { kind: "unconfirmed"; message: string };

export type SteerDeps = {
  api: Pick<MarkhorApi, "submitCommand">;
  clock: Pick<OutboxClock, "setTimeout">;
  onUnauthorized(): void;
};

/* a steer is time-bound: few retries */
const MAX_ATTEMPTS = 4;

export function steerCommand(input: {
  commandId: string;
  text: string;
  model: string | null;
  runId: string;
  environmentId: string;
}): SubmitCommand {
  return {
    command_id: input.commandId,
    kind: "steer",
    text: input.text,
    settings: { model: input.model },
    expected_run_id: input.runId,
    expected_environment_id: input.environmentId,
  };
}

function wait(clock: SteerDeps["clock"], ms: number): Promise<void> {
  return new Promise((resolve) => {
    clock.setTimeout(resolve, ms);
  });
}

const REFUSED_TEXT: Record<string, string> = {
  unsupported: "The agent cannot take a steer right now. Your text is still here.",
  environment_mismatch: "This chat is on a different server now. Reload and try again.",
  unauthorized: "The server did not accept the token.",
};

export type RetryDeps = Omit<SteerDeps, "api">;

/* same body on every attempt: replays are safe */
export async function retrySteer(
  deps: RetryDeps,
  send: (attempt: number) => Promise<SendDecision>,
  mismatch: string,
): Promise<SteerOutcome> {
  let reason = "no reply";

  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
    const decision = await send(attempt);

    switch (decision.kind) {
      case "accepted": {
        return { kind: "stored" };
      }
      case "retry": {
        reason = decision.reason;

        if (attempt + 1 < MAX_ATTEMPTS) {
          await wait(deps.clock, decision.delayMs);
        }

        break;
      }
      case "blocked": {
        const message = REFUSED_TEXT[decision.code] ?? decision.message;

        if (decision.code !== "unauthorized") {
          return { kind: "refused", message };
        }

        /* a 401 says nothing about earlier attempts */
        deps.onUnauthorized();
        return { kind: "unconfirmed", message };
      }
      case "rejected": {
        if (decision.code === "run_mismatch") {
          return { kind: "mismatch", message: mismatch };
        }

        const message = REFUSED_TEXT[decision.code] ?? `Not steered: ${decision.message}`;

        return { kind: "refused", message };
      }
    }
  }

  return { kind: "unconfirmed", message: `Steer not confirmed (${reason}).` };
}

export function submitSteer(
  deps: SteerDeps,
  conversationId: string,
  command: SubmitCommand,
): Promise<SteerOutcome> {
  return retrySteer(
    deps,
    async (attempt) =>
      decideSendReply(
        await deps.api.submitCommand(conversationId, command),
        attempt,
        command.command_id,
      ),
    "That turn ended before the steer arrived.",
  );
}
