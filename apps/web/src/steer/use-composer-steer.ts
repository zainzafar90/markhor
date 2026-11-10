import { useEffect, useRef, useState, useSyncExternalStore } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { steerGate, type SteerGate } from "./steer-gate.ts";
import { findSteerRecord, type SteerRecord } from "./steer-record.ts";
import { steerFromComposer, type ComposerSteerResult } from "./steer-replay.ts";
import { markStopping, useStopping } from "./steer-stop.ts";
import { useSteerTurn } from "./use-steer-turn.ts";

export type SteerState =
  | { kind: "idle" }
  | { kind: "sending" }
  | { kind: "mismatch"; message: string }
  | { kind: "failed"; message: string }
  /* the agent refused it; the server queued it */
  | { kind: "refused"; message: string }
  /* a saved steer nobody can read */
  | { kind: "broken"; message: string; key: string };

export type ComposerSteer = {
  gate: SteerGate;
  state: SteerState;
  steer(runId: string, text: string, model: string | null): Promise<void>;
  stopped(runId: string): void;
  /* broken: also discards the saved record */
  clear(): void;
};

export const steerClock = {
  setTimeout: (run: () => void, ms: number): unknown => window.setTimeout(run, ms),
};

const REFUSED = "The agent did not take your steer. It is queued and will send next.";

const EARLIER_FIRST = "Your earlier steer was sent first. Your new text is still in the box.";

function stateFor(result: ComposerSteerResult, typed: string | null): SteerState {
  switch (result.kind) {
    case "none": {
      return { kind: "idle" };
    }
    case "stored": {
      const differs = typed !== null && typed !== result.text;

      return differs ? { kind: "failed", message: EARLIER_FIRST } : { kind: "idle" };
    }
    case "mismatch": {
      return { kind: "mismatch", message: result.message };
    }
    case "broken": {
      return { kind: "broken", message: result.message, key: result.key };
    }
    case "unconfirmed": {
      return { kind: "failed", message: `${result.message} Steer again to retry it.` };
    }
    case "refused":
    case "unsaved": {
      return { kind: "failed", message: result.message };
    }
  }
}

function refusedState(reason: string): SteerState {
  return { kind: "refused", message: `${REFUSED} ${reason}` };
}

/* a steer is never queued locally: online only */
export function useComposerSteer(input: {
  store: TranscriptStore;
  harness: Harness | null;
  acpAgent?: AcpAgent | undefined;
  text: string;
  staged: number;
  /* the server stored this text */
  onStored(text: string): void;
  /* true when unsent text went back in box */
  onRestore(text: string): Promise<boolean>;
}): ComposerSteer {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const turn = useSteerTurn(input.store);
  const stopping = useStopping(turn?.runId ?? null);
  const [state, setState] = useState<SteerState>({ kind: "idle" });
  const { steerRefusals } = input.store;
  const refusal = useSyncExternalStore(steerRefusals.subscribe, steerRefusals.latest);
  const busy = useRef(false);
  const replayed = useRef<string | null>(null);
  const conversationId = input.store.conversationId;
  const environmentId = environment?.environment_id ?? null;
  const gate = steerGate({
    turn,
    harness: input.harness,
    acpAgent: input.acpAgent,
    steerHarnesses: environment?.steer_harnesses ?? [],
    stopping,
    offline: connection === "offline",
    staged: input.staged,
    text: input.text,
  });

  /* typed null: replay a saved steer only */
  async function run(
    serverId: string,
    fresh: SteerRecord | null,
    typed: string | null,
  ): Promise<void> {
    if (busy.current) {
      return;
    }

    busy.current = true;
    setState({ kind: "sending" });

    const result = await steerFromComposer(
      {
        api: session.api,
        clock: steerClock,
        storage: session.storage,
        restore: input.onRestore,
        onUnauthorized: session.reportUnauthorized,
      },
      serverId,
      conversationId,
      fresh,
    );

    busy.current = false;

    if (result.kind === "stored") {
      input.onStored(result.text);
    }

    setState(stateFor(result, typed));
  }

  /* the spec's in-flight retry, once per chat */
  useEffect(() => {
    const target = `${environmentId}:${conversationId}`;

    if (environmentId === null || connection !== "connected" || replayed.current === target) {
      return;
    }

    replayed.current = target;

    let saved = true;

    try {
      saved = findSteerRecord(session.storage, environmentId, conversationId) !== null;
    } catch {
      /* run reports the storage failure */
    }

    if (saved) {
      void run(environmentId, null, null);
    }
  });

  return {
    gate,
    state: refusal !== null && state.kind === "idle" ? refusedState(refusal.reason) : state,
    async steer(runId, text, model) {
      if (environmentId === null) {
        return;
      }

      const fresh = {
        command_id: uuidV7(),
        conversation_id: conversationId,
        text,
        model,
        expected_run_id: runId,
      };

      steerRefusals.clear();
      await run(environmentId, fresh, text);
    },
    stopped: markStopping,
    clear() {
      if (state.kind === "broken") {
        session.storage.removeItem(state.key);
      }

      steerRefusals.clear();
      setState({ kind: "idle" });
    },
  };
}
