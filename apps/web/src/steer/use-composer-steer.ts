import { useState } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { steerGate, type SteerGate } from "./steer-gate.ts";
import { steerCommand, submitSteer } from "./steer-submit.ts";
import { useSteerTurn } from "./use-steer-turn.ts";

export type SteerState =
  | { kind: "idle" }
  | { kind: "sending" }
  | { kind: "mismatch"; message: string }
  | { kind: "failed"; message: string };

export type ComposerSteer = {
  gate: SteerGate;
  state: SteerState;
  /* resolves true once the server stored it */
  steer(runId: string, text: string, model: string | null): Promise<boolean>;
  stopped(runId: string): void;
  clear(): void;
};

export const steerClock = {
  setTimeout: (run: () => void, ms: number): unknown => window.setTimeout(run, ms),
};

/* a steer is never queued locally: online only */
export function useComposerSteer(input: {
  store: TranscriptStore;
  harness: Harness | null;
  text: string;
  staged: number;
}): ComposerSteer {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const turn = useSteerTurn(input.store);
  const [stoppedRun, setStoppedRun] = useState<string | null>(null);
  const [state, setState] = useState<SteerState>({ kind: "idle" });
  const gate = steerGate({
    turn,
    harness: input.harness,
    steerHarnesses: environment?.steer_harnesses ?? [],
    stopping: turn !== null && turn.runId === stoppedRun,
    offline: connection === "offline",
    staged: input.staged,
    text: input.text,
  });

  async function steer(runId: string, text: string, model: string | null): Promise<boolean> {
    if (environment === null || state.kind === "sending") {
      return false;
    }

    setState({ kind: "sending" });

    const command = steerCommand({
      commandId: uuidV7(),
      text,
      model,
      runId,
      environmentId: environment.environment_id,
    });
    const outcome = await submitSteer(
      { api: session.api, clock: steerClock, onUnauthorized: session.reportUnauthorized },
      input.store.conversationId,
      command,
    );

    switch (outcome.kind) {
      case "stored": {
        setState({ kind: "idle" });
        return true;
      }
      case "mismatch": {
        setState({ kind: "mismatch", message: outcome.message });
        return false;
      }
      case "refused":
      case "unconfirmed": {
        setState({ kind: "failed", message: outcome.message });
        return false;
      }
    }
  }

  return {
    gate,
    state,
    steer,
    stopped: setStoppedRun,
    clear: () => setState({ kind: "idle" }),
  };
}
