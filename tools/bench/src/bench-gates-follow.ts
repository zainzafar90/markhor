import type { Gate } from "./bench-gates.ts";
import type { FollowResult } from "./scenario-follow.ts";
import type { SendFollowResult } from "./scenario-send-follow.ts";

/* S8 from the wave A jitter fix */
export function followGates(follow: FollowResult, sent: SendFollowResult): Gate[] {
  return [
    {
      scenario: "S8",
      name: "Painted frames off the bottom right after send",
      target: "0",
      measured: `${sent.framesOffBottom} of ${sent.paintedFrames} (worst ${sent.worstGapPx} px)`,
      pass: sent.paintedFrames > 0 && sent.framesOffBottom === 0,
    },
    {
      scenario: "S8",
      name: "Painted frames off the bottom while following a stream",
      target: "0",
      measured: `${follow.framesOffBottom} of ${follow.paintedFrames} (worst ${follow.worstGapPx} px)`,
      pass: follow.paintedFrames > 0 && follow.framesOffBottom === 0,
    },
    {
      scenario: "S8",
      name: "Painted frames where the newest row covers the Working line",
      target: "0",
      measured: `${follow.tailOverlapFrames} of ${follow.paintedFrames}`,
      pass: follow.paintedFrames > 0 && follow.tailOverlapFrames === 0,
    },
    {
      scenario: "S8",
      name: "Scrolling up during a stream stays put",
      target: "gap ≥ 250 px after 1 s",
      measured: `${follow.gapAfterScrollUpPx} px`,
      pass: Number.isFinite(follow.gapAfterScrollUpPx) && follow.gapAfterScrollUpPx >= 250,
    },
  ];
}
