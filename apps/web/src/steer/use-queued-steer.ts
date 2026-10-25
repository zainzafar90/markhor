import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { Block } from "../contract/block-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { steerGate, type SteerGate } from "./steer-gate.ts";
import { steerQueued } from "./steer-queued.ts";
import { steerClock } from "./use-composer-steer.ts";
import { useChatHarness, useSteerTurn } from "./use-steer-turn.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type QueuedSteerAction = {
  gate: SteerGate;
  steer(): Promise<{ ok: true } | { ok: false; message: string }>;
};

/* B2: a queued row moves into the running turn */
export function useQueuedSteer(store: TranscriptStore, block: UserBlock): QueuedSteerAction {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const harness = useChatHarness();
  const turn = useSteerTurn(store);
  const gate = steerGate({
    turn,
    harness,
    steerHarnesses: environment?.steer_harnesses ?? [],
    stopping: false,
    offline: connection === "offline",
    staged: block.attachments?.length ?? 0,
    text: block.text,
  });

  return {
    gate,
    async steer() {
      if (gate.kind !== "ready" || environment === null || block.command_id === null) {
        return { ok: false, message: gate.kind === "off" ? gate.reason : "Nothing to steer now." };
      }

      const outcome = await steerQueued(
        { api: session.api, clock: steerClock, onUnauthorized: session.reportUnauthorized },
        {
          conversationId: store.conversationId,
          rowCommandId: block.command_id,
          text: block.text,
          runId: gate.runId,
        },
        environment.environment_id,
      );

      return outcome.kind === "steered" ? { ok: true } : { ok: false, message: outcome.message };
    },
  };
}
