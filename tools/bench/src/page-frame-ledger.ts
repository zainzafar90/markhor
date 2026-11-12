/* self-contained; stringified into the page */
export type FrameLedger<T> = {
  add(item: T): void;
  /* a frame's paint message fired: hand back everything waiting */
  settle(): T[];
};

/* each item is credited to the first paint message after it was added */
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
