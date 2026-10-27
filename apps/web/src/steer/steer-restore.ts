import type { ComposerText } from "../composer/use-composer-text.ts";

/* earlier steer first; the newer text stays below it */
export function mergeEarlierSteer(now: string, earlier: string): string {
  if (now === earlier) {
    return now;
  }

  return now === "" ? earlier : `${earlier}\n\n${now}`;
}

export function restoreEarlierSteer(draft: ComposerText, earlier: string): void {
  draft.restoreText(mergeEarlierSteer(draft.read(), earlier));
}
