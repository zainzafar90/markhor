/* offset of the next output byte this viewer needs; null before any */
export type StreamTracker = { next: number | null };

export type ChunkAction =
  | { kind: "write"; bytes: Uint8Array }
  | { kind: "ignore" }
  | { kind: "gap" };

export type SnapshotAction = { kind: "reset"; bytes: Uint8Array; dropped: boolean };

export function newTracker(): StreamTracker {
  return { next: null };
}

export function resumeOffset(tracker: StreamTracker): number {
  return tracker.next ?? 0;
}

export function acceptChunk(
  tracker: StreamTracker,
  chunk: { offset: number; bytes: Uint8Array },
): { tracker: StreamTracker; action: ChunkAction } {
  const next = tracker.next ?? chunk.offset;
  const end = chunk.offset + chunk.bytes.length;

  if (chunk.offset > next) {
    return { tracker, action: { kind: "gap" } };
  }

  if (end <= next) {
    return { tracker, action: { kind: "ignore" } };
  }

  const fresh = chunk.bytes.subarray(next - chunk.offset);

  return { tracker: { next: end }, action: { kind: "write", bytes: fresh } };
}

export function acceptSnapshot(snapshot: { offset: number; bytes: Uint8Array; dropped: boolean }): {
  tracker: StreamTracker;
  action: SnapshotAction;
} {
  return {
    tracker: { next: snapshot.offset },
    action: { kind: "reset", bytes: snapshot.bytes, dropped: snapshot.dropped },
  };
}
