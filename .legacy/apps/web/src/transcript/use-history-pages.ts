import { useInfiniteQuery } from "@tanstack/react-query";
import { readPage } from "./transcript-api";

export function useHistoryPages(fixture: string) {
  return useInfiniteQuery({
    queryKey: ["transcript", fixture],
    initialPageParam: null as number | null,
    queryFn: ({ pageParam, signal }) => readPage(fixture, pageParam, signal),
    getPreviousPageParam: (page) => page.before ?? undefined,
    getNextPageParam: () => undefined,
    maxPages: 4,
    staleTime: Infinity,
    gcTime: 60_000,
    retry: false,
    refetchOnWindowFocus: false,
  });
}
