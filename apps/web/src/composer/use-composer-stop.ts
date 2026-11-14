import { useEffect, useState, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { clearStopping, markStopping } from "../steer/steer-stop.ts";
import {
  interruptStateFor,
  STOP_PENDING_MAX_MS,
  stopFailureText,
  stopPhase,
} from "./composer-stop-state.ts";

type Pressed = { runId: string; at: number };

type Stop = { pending: boolean; stop(): void };

/* Stop stays pending until the run ends or the interrupt fails */
export function useComposerStop(input: {
  conversationId: string;
  environmentId: string | null;
  runId: string | null;
  onFailed(text: string): void;
}): Stop {
  const { outbox } = useAppSession();
  const entries = useSyncExternalStore(outbox.subscribe, outbox.entries);
  const [pressed, setPressed] = useState<Pressed | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const own = pressed !== null && pressed.runId === input.runId ? pressed : null;
  const phase = stopPhase({
    stoppedAt: own?.at ?? null,
    now,
    interrupt: interruptStateFor(entries, input.runId),
  });
  const { onFailed } = input;

  useEffect(() => {
    if (own === null) {
      return;
    }

    const timer = setTimeout(() => setNow(Date.now()), STOP_PENDING_MAX_MS);

    return () => clearTimeout(timer);
  }, [own]);

  useEffect(() => {
    const text = stopFailureText(phase);

    if (own !== null && text !== null) {
      clearStopping(own.runId);
      setPressed(null);
      onFailed(text);
    }
  }, [phase, own, onFailed]);

  return {
    pending: phase === "pending",
    stop() {
      if (input.runId === null || input.environmentId === null || phase === "pending") {
        return;
      }

      const at = Date.now();

      markStopping(input.runId);
      setNow(at);
      setPressed({ runId: input.runId, at });
      outbox.interrupt(input.conversationId, input.runId, input.environmentId);
    },
  };
}
