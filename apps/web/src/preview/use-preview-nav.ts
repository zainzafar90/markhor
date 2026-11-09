import { useCallback, useState } from "react";

import { EMPTY_TRAIL, stepTrail, visitStop, type TrailStop } from "./preview-trail.ts";
import type { OpenRequest } from "./use-preview-view.ts";

type PreviewNav = {
  canBack: boolean;
  canForward: boolean;
  back(): void;
  forward(): void;
  visit(stop: TrailStop, confirmed: boolean): void;
  /* frame-reached pages: recorded, never reloaded */
  follow(stop: TrailStop): void;
  forget(): void;
};

export function usePreviewNav(
  openPort: number | null,
  onShow: () => void,
  open: (request: OpenRequest) => void,
  reopen: (path: string) => void,
): PreviewNav {
  const [trail, setTrail] = useState(EMPTY_TRAIL);

  /* same server keeps its frame on screen */
  const show = useCallback(
    (stop: TrailStop, confirmed: boolean) => {
      onShow();

      if (stop.port === openPort) {
        reopen(stop.path);
      } else {
        open({ ...stop, confirmed });
      }
    },
    [onShow, open, openPort, reopen],
  );

  const visit = useCallback(
    (stop: TrailStop, confirmed: boolean) => {
      setTrail((current) => visitStop(current, stop));
      show(stop, confirmed);
    },
    [show],
  );

  function step(by: -1 | 1): void {
    const next = stepTrail(trail, by);
    const stop = next?.stops[next.at];

    if (next && stop) {
      setTrail(next);
      show(stop, true);
    }
  }

  return {
    canBack: stepTrail(trail, -1) !== null,
    canForward: stepTrail(trail, 1) !== null,
    back: () => step(-1),
    forward: () => step(1),
    visit,
    follow: useCallback((stop: TrailStop) => setTrail((current) => visitStop(current, stop)), []),
    forget: useCallback(() => setTrail(EMPTY_TRAIL), []),
  };
}
