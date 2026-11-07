import type { QueryClient, QueryKey } from "@tanstack/react-query";

export const PREFETCH_GC_MS = 30_000;

type Read = { queryKey: QueryKey; queryFn: () => Promise<unknown> };

/* newer hover cancels older read */
export function createPrefetcher(client: QueryClient): (read: Read) => void {
  let pending: QueryKey | null = null;

  function cancelOlder(next: QueryKey): void {
    const older = pending;

    if (older === null || JSON.stringify(older) === JSON.stringify(next)) {
      return;
    }

    const query = client.getQueryCache().find({ queryKey: older, exact: true });

    if (query !== undefined && query.getObserversCount() === 0) {
      void client.cancelQueries({ queryKey: older, exact: true });
    }
  }

  return (read) => {
    if (client.getQueryData(read.queryKey) !== undefined) {
      return;
    }

    cancelOlder(read.queryKey);
    pending = read.queryKey;

    void client.prefetchQuery({ ...read, gcTime: PREFETCH_GC_MS, retry: false }).finally(() => {
      if (pending === read.queryKey) {
        pending = null;
      }
    });
  };
}
