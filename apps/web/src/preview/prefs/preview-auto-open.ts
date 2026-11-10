import type { HomeStop } from "./preview-home-store.ts";

/* the home server if it runs, else a lone server */
export function autoOpenStop(
  home: HomeStop | null,
  ports: readonly number[],
  solePort: number | null,
): HomeStop | null {
  if (home !== null && ports.includes(home.port)) {
    return home;
  }

  return solePort === null ? null : { port: solePort, path: "/" };
}
