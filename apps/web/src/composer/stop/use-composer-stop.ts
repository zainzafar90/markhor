import { useEffect, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { clearStopping, markStopping } from "../../steer/steer-stop.ts";
import {
  interruptStateFor,
  STOP_PENDING_MAX_MS,
  stopFailureText,
  stopPhase,
} from "./composer-stop-state.ts";

type Pressed = { runId: string; at: number };

type Stop = { pending: boolean; stop(): void };

/* pending until the run ends or fails */
export function useComposerStop(input: {
  conversationId: string;
  environmentId: string | null;
  runId: string | null;
  onFailed(text: string): void;
}): Stop {
  const { outbox } = useAppSession();
  const [pressed, setPressed] = useState<Pressed | null>(null);
  const own = pressed !== null && pressed.runId === input.runId ? pressed : null;
  const { onFailed } = input;

  useEffect(() => {
    if (own === null) {
      return;
    }

    const check = (): void => {
      const text = stopFailureText(
        stopPhase({
          stoppedAt: own.at,
          now: Date.now(),
          interrupt: interruptStateFor(outbox.entries(), own.runId),
        }),
      );

      if (text !== null) {
        clearStopping(own.runId);
        setPressed(null);
        onFailed(text);
      }
    };
    const timer = setTimeout(check, STOP_PENDING_MAX_MS);
    const unsubscribe = outbox.subscribe(check);

    return () => {
      clearTimeout(timer);
      unsubscribe();
    };
  }, [own, outbox, onFailed]);

  return {
    pending: own !== null,
    stop() {
      if (input.runId === null || input.environmentId === null || own !== null) {
        return;
      }

      markStopping(input.runId);
      setPressed({ runId: input.runId, at: Date.now() });
      outbox.interrupt(input.conversationId, input.runId, input.environmentId);
    },
  };
}
