import type { HomeStop } from "./preview-home-store.ts";

/* home first, then a lone server */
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
