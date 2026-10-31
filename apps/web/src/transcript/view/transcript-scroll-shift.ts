import type { Virtualizer } from "@tanstack/react-virtual";

type Instance = Virtualizer<HTMLDivElement, Element>;

export type ScrollWrite = (
  offset: number,
  options: { adjustments?: number; behavior?: ScrollBehavior },
  instance: Instance,
) => void;

/* measure shifts move pinned views; repin after landing */
export function pinAfterShift(
  write: ScrollWrite,
  stuck: () => boolean,
  pin: (instance: Instance) => void,
): ScrollWrite {
  return (offset, options, instance) => {
    write(offset, options, instance);

    if ((options.adjustments ?? 0) !== 0 && stuck()) {
      queueMicrotask(() => pin(instance));
    }
  };
}
