import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { Block } from "../contract/block-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { sendNowState, type SendNow } from "./queued-send-now.ts";
import { steerGate } from "./steer-gate.ts";
import { steerQueued } from "./steer-queued.ts";
import { useStopping } from "./steer-stop.ts";
import { steerClock } from "./use-composer-steer.ts";
import { useChatHarness, useSteerTurn } from "./use-steer-turn.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type QueuedSteerAction = {
  state: SendNow;
  /* text: the row's, or its edit box's */
  steer(): Promise<{ ok: true } | { ok: false; message: string }>;
};

/* B2: Send now moves a queued row into the turn */
export function useQueuedSteer(
  store: TranscriptStore,
  block: UserBlock,
  text: string,
): QueuedSteerAction {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const harness = useChatHarness();
  const turn = useSteerTurn(store);
  const stopping = useStopping(turn?.runId ?? null);
  const state = sendNowState(
    steerGate({
      turn,
      harness,
      steerHarnesses: environment?.steer_harnesses ?? [],
      stopping,
      offline: connection === "offline",
      staged: block.attachments?.length ?? 0,
      text,
    }),
  );

  return {
    state,
    async steer() {
      if (state.kind !== "ready" || environment === null || block.command_id === null) {
        return { ok: false, message: state.kind === "off" ? state.reason : "Not ready yet." };
      }

      const outcome = await steerQueued(
        { api: session.api, clock: steerClock, onUnauthorized: session.reportUnauthorized },
        {
          conversationId: store.conversationId,
          rowCommandId: block.command_id,
          text,
          runId: state.runId,
        },
        environment.environment_id,
      );

      return outcome.kind === "steered" ? { ok: true } : { ok: false, message: outcome.message };
    },
  };
}
