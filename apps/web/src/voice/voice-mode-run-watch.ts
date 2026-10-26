/* before: the run going when the words were sent */
export type RunWatch = { before: string | null; tracked: string | null };

export function startWatch(before: string | null): RunWatch {
  return { before, tracked: null };
}

/* finished names the tracked run once it is no longer the active one */
export function stepWatch(
  watch: RunWatch,
  active: string | null,
): { watch: RunWatch; finished: string | null } {
  if (watch.tracked === null) {
    const started = active !== null && active !== watch.before;

    return { watch: started ? { ...watch, tracked: active } : watch, finished: null };
  }

  return { watch, finished: active === watch.tracked ? null : watch.tracked };
}
