/* self-contained; stringified into the page */
export type FrameLedger<T> = {
  add(item: T): void;
  settle(): T[];
};

export function createFrameLedger<T>(): FrameLedger<T> {
  let waiting: T[] = [];

  return {
    add(item) {
      waiting.push(item);
    },
    settle() {
      const credited = waiting;

      waiting = [];

      return credited;
    },
  };
}
