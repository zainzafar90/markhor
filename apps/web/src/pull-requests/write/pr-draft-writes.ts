import type { PrDraftKey } from "./pr-draft-queries.ts";

type DraftWrites = {
  run<T>(write: () => Promise<T>): Promise<T>;
};

export function createDraftWrites(): DraftWrites {
  let pending: Promise<unknown> = Promise.resolve();

  return {
    run(write) {
      const result = pending.then(write, write);

      pending = result;

      return result;
    },
  };
}

const activeDrafts = new Map<string, { writes: DraftWrites; pending: number }>();

export function draftWrites(environment: string, key: PrDraftKey): DraftWrites {
  const id = JSON.stringify([environment, key.projectId, key.number, key.kind, key.threadId]);

  return {
    run(write) {
      const queue = activeDrafts.get(id) ?? { writes: createDraftWrites(), pending: 0 };

      activeDrafts.set(id, queue);
      queue.pending += 1;

      return queue.writes.run(write).finally(() => {
        queue.pending -= 1;

        if (queue.pending === 0) {
          activeDrafts.delete(id);
        }
      });
    },
  };
}
