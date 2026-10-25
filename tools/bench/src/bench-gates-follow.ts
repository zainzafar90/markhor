import type { Gate } from "./bench-gate-builders.ts";
import type { FollowResult } from "./scenario-follow.ts";
import type { ProbeCheckResult } from "./scenario-probe-check.ts";
import type { ReflowFollowResult } from "./scenario-reflow-follow.ts";
import type { SendFollowResult } from "./scenario-send-follow.ts";

const PROBE_MIN_FRAMES = 30;
const PROBE_CATCH_SHARE = 0.9;
const ANCHOR_DRIFT_PX = 1;

export type FollowResults = {
  follow: FollowResult;
  sent: SendFollowResult;
  probe: ProbeCheckResult;
  reflow: ReflowFollowResult;
};

/* frames are read after each frame's last layout pass, not as pixels */
export function followGates({ follow, sent, probe, reflow }: FollowResults): Gate[] {
  return [
    {
      scenario: "S8",
      name: "Probe self-check: sees a scroll set in a later observer pass",
      target: `≥ ${PROBE_CATCH_SHARE * 100}% of ≥ ${PROBE_MIN_FRAMES} frames`,
      measured: `${probe.caught} of ${probe.frames}`,
      value: probe.caught,
      kind: "plain",
      pass: probe.frames >= PROBE_MIN_FRAMES && probe.caught >= probe.frames * PROBE_CATCH_SHARE,
    },
    {
      scenario: "S8",
      name: "Frames off the bottom right after send (last layout pass)",
      target: "0",
      measured: `${sent.framesOffBottom} of ${sent.paintedFrames} (worst ${sent.worstGapPx} px)`,
      value: sent.framesOffBottom,
      kind: "plain",
      pass: sent.paintedFrames > 0 && sent.framesOffBottom === 0,
    },
    {
      scenario: "S8",
      name: "Frames off the bottom while following a stream (last layout pass)",
      target: "0",
      measured: `${follow.framesOffBottom} of ${follow.paintedFrames} (worst ${follow.worstGapPx} px)`,
      value: follow.framesOffBottom,
      kind: "plain",
      pass: follow.paintedFrames > 0 && follow.framesOffBottom === 0,
    },
    {
      scenario: "S8",
      name: "Every row rewraps at once while following: stays at the bottom",
      target: "0 frames off, gap ≤ 2 px after",
      measured:
        `${reflow.framesOffBottom} of ${reflow.frames} off (worst ${reflow.worstGapPx} px), ` +
        `gap after ${reflow.gapAfterPx} px`,
      value: reflow.framesOffBottom,
      kind: "plain",
      pass: reflow.frames > 0 && reflow.framesOffBottom === 0 && reflow.gapAfterPx <= 2,
    },
    {
      scenario: "S8",
      name: "Newest row and Working line on screen, not overlapping, while streaming",
      target: "0 overlapping, 0 missing",
      measured:
        `${follow.tailOverlapFrames} overlapping of ${follow.validTargetFrames} valid, ` +
        `${follow.missingTargetFrames} missing`,
      value: follow.tailOverlapFrames,
      kind: "plain",
      pass:
        follow.validTargetFrames > 0 &&
        follow.tailOverlapFrames === 0 &&
        follow.missingTargetFrames === 0,
    },
    {
      scenario: "S8",
      name: "Scrolled up during a stream: a visible row holds its screen position",
      target: `≤ ${ANCHOR_DRIFT_PX} px drift over 1 s`,
      measured: `${follow.anchorDriftPx} px`,
      value: follow.anchorDriftPx,
      kind: "plain",
      pass: follow.anchorDriftPx <= ANCHOR_DRIFT_PX,
    },
    {
      scenario: "S8",
      name: "Scrolled up during a stream: stays away from the bottom",
      target: "gap ≥ 250 px after 1 s",
      measured: `${follow.gapAfterScrollUpPx} px`,
      value: follow.gapAfterScrollUpPx,
      kind: "plain",
      pass: Number.isFinite(follow.gapAfterScrollUpPx) && follow.gapAfterScrollUpPx >= 250,
    },
  ];
}
