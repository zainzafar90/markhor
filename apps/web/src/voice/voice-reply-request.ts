import type { ReadOwner, Reader } from "./voice-reader-types.ts";
import type { Segment } from "./voice-speakable.ts";

export function createReplyRequest<T>(deps: {
  reader: Reader;
  prepare(source: T, runId: string): Promise<Segment[]>;
  watch(source: T, owner: ReadOwner, stop: () => void): () => void;
}): (source: T, owner: ReadOwner) => Promise<void> {
  let latest = 0;
  let unwatch: (() => void) | null = null;
  let preparing = false;
  let readingOwner: ReadOwner | null = null;

  deps.reader.subscribe(() => {
    const state = deps.reader.state();

    if (!preparing && (state.kind !== "reading" || state.owner !== readingOwner)) {
      unwatch?.();
      unwatch = null;
    }
  });

  return async (source, owner) => {
    const mine = (latest += 1);

    unwatch?.();
    deps.reader.stop();
    preparing = true;
    readingOwner = owner;
    unwatch = deps.watch(source, owner, () => {
      latest += 1;
      preparing = false;
      unwatch?.();
      unwatch = null;
      deps.reader.stop();
    });

    try {
      const segments = await deps.prepare(source, owner.runId);

      if (mine === latest) {
        preparing = false;
        deps.reader.start(owner, segments);
      }
    } catch (error) {
      if (mine === latest) {
        preparing = false;
        deps.reader.fail(
          owner,
          error instanceof Error ? error.message : "Could not read this reply",
        );
      }
    }
  };
}
