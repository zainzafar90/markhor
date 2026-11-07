import { useEffect, useState } from "react";

import type { CodeLine } from "../markdown/parse/markdown-tree.ts";

const CHUNKS_PER_FRAME = 4;

/* toning all chunks at once blocks the frame */
export function useToneReach(chunks: number, tones: readonly CodeLine[] | null): number {
  const [state, setState] = useState<{ tones: readonly CodeLine[] | null; reach: number }>({
    tones,
    reach: 0,
  });
  const reach = tones !== null && state.tones === tones ? state.reach : 0;

  useEffect(() => {
    if (tones === null || reach >= chunks) {
      return;
    }

    const frame = requestAnimationFrame(() =>
      setState({ tones, reach: Math.min(reach + CHUNKS_PER_FRAME, chunks) }),
    );

    return () => cancelAnimationFrame(frame);
  }, [tones, reach, chunks]);

  return reach;
}
