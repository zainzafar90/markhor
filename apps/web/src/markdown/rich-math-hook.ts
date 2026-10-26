import { useEffect, useState } from "react";

import type { MathOutcome } from "./rich-math-client.ts";
import { mathClient } from "./rich-math-spawn.ts";

export type MathState = { kind: "loading" } | MathOutcome;

type Settled = { tex: string; display: boolean; outcome: MathOutcome };

/* loading until the worker answers; a cached formula never flashes */
export function useMath(tex: string, display: boolean): MathState {
  const client = mathClient();
  const [settled, setSettled] = useState<Settled | null>(null);
  const hit = client.peek(tex, display);

  useEffect(() => {
    if (client.peek(tex, display) !== undefined) {
      return;
    }

    let live = true;

    void client.render(tex, display).then((outcome) => {
      if (live) {
        setSettled({ tex, display, outcome });
      }
    });

    return () => {
      live = false;
    };
  }, [client, tex, display]);

  if (hit !== undefined) {
    return hit;
  }

  const fresh = settled?.tex === tex && settled.display === display;

  return fresh ? settled.outcome : { kind: "loading" };
}
