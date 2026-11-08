const HOLD_MS = 10_000;

type Locks = Pick<LockManager, "request">;

/* first tab to ask wins; others stay silent */
export function claimBanner(
  key: string,
  locks: Locks | undefined = navigator.locks,
): Promise<boolean> {
  if (locks === undefined) {
    return Promise.resolve(true);
  }

  return new Promise((resolve) => {
    locks
      .request(`markhor-banner:${key}`, { ifAvailable: true }, (lock) => {
        resolve(lock !== null);

        return lock === null ? undefined : new Promise((release) => setTimeout(release, HOLD_MS));
      })
      .catch((error: unknown) => {
        console.warn("markhor: banner claim failed", { error });
        resolve(true);
      });
  });
}
