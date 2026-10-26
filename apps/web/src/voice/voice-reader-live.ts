import type { ReadOwner, ReadState } from "./voice-reader-types.ts";
import type { Segment } from "./voice-speakable.ts";
import type { SpeakHandle } from "./voice-synth-types.ts";

export type Live = {
  owner: ReadOwner;
  segments: readonly Segment[];
  index: number;
  handle: SpeakHandle;
  paused: boolean;
  started: boolean;
  stale: boolean;
  token: number;
};

export function snapshotOf(
  live: Live | null,
  failure: { owner: ReadOwner; message: string } | null,
): ReadState {
  if (live !== null) {
    const segment = live.segments[live.index];

    if (segment !== undefined) {
      return {
        kind: "reading",
        phase: live.paused ? "paused" : "speaking",
        owner: live.owner,
        index: live.index,
        total: live.segments.length,
        segment,
      };
    }
  }

  return failure === null ? { kind: "idle" } : { kind: "failed", ...failure };
}
