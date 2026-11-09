import { isTestFile } from "./diff-test-file.ts";

/* the jump target stays even when it is a test */
export function visibleFiles<F extends { path: string }>(
  files: readonly F[],
  hideTests: boolean,
  target: string | undefined,
): readonly F[] {
  return hideTests ? files.filter((file) => file.path === target || !isTestFile(file.path)) : files;
}
