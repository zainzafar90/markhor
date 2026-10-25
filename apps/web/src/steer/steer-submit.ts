import type { ZenroApi } from "../api/zenro-api.ts";
import type { SubmitCommand } from "../contract/command-contract.ts";
import { decideSendReply } from "../send/send-decision.ts";
import type { OutboxClock } from "../send/send-outbox.ts";

export type SteerOutcome =
  | { kind: "stored" }
  | { kind: "mismatch"; message: string }
  | { kind: "refused"; message: string }
  | { kind: "unconfirmed"; message: string };

export type SteerDeps = {
  api: Pick<ZenroApi, "submitCommand">;
  clock: Pick<OutboxClock, "setTimeout">;
  onUnauthorized(): void;
};

/* a steer is time-bound: few retries, never stored */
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

/* same command id on every attempt: replays are safe */
export async function submitSteer(
  deps: SteerDeps,
  conversationId: string,
  command: SubmitCommand,
): Promise<SteerOutcome> {
  let reason = "no reply";

  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
    const result = await deps.api.submitCommand(conversationId, command);
    const decision = decideSendReply(result, attempt, command.command_id);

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
        if (decision.code === "unauthorized") {
          deps.onUnauthorized();
        }

        return { kind: "refused", message: REFUSED_TEXT[decision.code] ?? decision.message };
      }
      case "rejected": {
        if (decision.code === "run_mismatch") {
          return { kind: "mismatch", message: "That turn ended before the steer arrived." };
        }

        const message = REFUSED_TEXT[decision.code] ?? `Not steered: ${decision.message}`;

        return { kind: "refused", message };
      }
    }
  }

  return { kind: "unconfirmed", message: `Steer not confirmed (${reason}).` };
}
